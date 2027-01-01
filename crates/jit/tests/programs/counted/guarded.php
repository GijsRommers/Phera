<?php
declare(strict_types=1);

require __DIR__ . '/scale.php';
function via(Scale $s, int $x, int $y) { return $s->diff($y, $x); }

/** @phpstan-param float $x */
function halfSum($x, float $y) { return ($x + $y) * 0.5; }

class Point {
    public int $pad = 100;
    public float $x = 2.5;
}
/** @param Point $p */
function shifted($p, float $offset) { return $p->x + $offset; }
class Unrelated {
    public float $x = 23.5;
}
class WrongTag {
    public int $pad = 1;
    public string $x = "10";
}
class Hook {
    public int $pad = 1;
    public float $x {
        get { echo "hook\n"; return 4.5; }
    }
}

$p = new Point;
$s = new Scale;
for ($i = 0; $i < 50; ++$i) {
    $a = via($s, $i, 80);
    $b = shifted($p, 0.5);
    $c = halfSum(0.5, 1.0);
}
var_dump($a, $b, $c, shifted(new Unrelated, 1.0), shifted(new WrongTag, 0.5), shifted(new Hook, 2.0));
$ref =& $p->x;
$ref = 7.5;
var_dump(shifted($p, 0.5), halfSum(3, 5.0), halfSum('4', 6.0));
foreach ([fn() => via($s, PHP_INT_MIN, 1), fn() => halfSum([], 3.0)] as $call) {
    try { var_dump($call()); }
    catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
