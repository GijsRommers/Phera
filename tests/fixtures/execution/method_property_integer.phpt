--TEST--
Property arithmetic falls back on overflow, hooks and references, and ordered branches keep floating point semantics
--FILE--
<?php
class NumericProperty {
    public $n = 0;
    function next() { return $this->n + 1; }
    function twice(): int { return $this->n * 2; }
    function prior(): float { return $this->n - 2; }
}
class HookedProperty extends NumericProperty {
    public $n { get { echo "read "; return 4; } }
}
function nextValue($obj) {
    $v = 0;
    for ($i=0; $i<256; ++$i) $v = $obj->next();
    return $v;
}
function compare($v) {
    try {
        echo ($v < 2) ? 'l' : '-', ($v <= 2) ? 'L' : '-',
             ($v > 2) ? 'g' : '-', ($v >= 2) ? 'G' : '-',
             ($v === 2) ? 'i' : '-', ($v == 2) ? 'e' : '-', "\n";
    } finally {}
}
$r = new NumericProperty;
foreach ([2, 4, PHP_INT_MAX, 0.5, '4', 9] as $n) {
    $r->n = $n;
    var_dump(nextValue($r));
}
$ref =& $r->n;
$ref = 6;
var_dump(nextValue($r), $r->twice(), $r->prior());
$h = new HookedProperty;
for ($i=0; $i<3; ++$i) var_dump($h->next());
foreach ([NAN, INF, -INF, -0.0, 1.5, 2.0, 2, 3.25, '2'] as $x) compare($x);
--EXPECT--
int(3)
int(5)
float(9.223372036854776E+18)
float(1.5)
int(5)
int(10)
int(7)
int(12)
float(4)
read int(5)
read int(5)
read int(5)
------
--gG--
lL----
lL----
lL----
-L-G-e
-L-Gie
--gG--
-L-G-e
