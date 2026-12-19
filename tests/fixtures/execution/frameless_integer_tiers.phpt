--TEST--
Repeated arithmetic method calls respect overrides, aliases and exceptions when an integer guard fails
--FILE--
<?php
declare(strict_types=1);
class Score {
    function points(int $a, int $b, int $c = 3, int $d = 1): int {
        return ($a - $b) * $c + $d;
    }
}
class Shift extends Score {
    function points(int $a, int $b, int $c = 3, int $d = 1): int {
        return ($a << $b) + $c - $d;
    }
}
function tally(Score $s, $b, int $rounds): int {
    $sum = 0;
    $multiplier = 7;
    for ($i = 0; $i < $rounds; ++$i) {
        $p = $s->points($i, $b);
        $sum += $s->points($p, $b, $multiplier);
        $sum += $s->points($i, $b, $multiplier, $p);
    }
    return $sum;
}
function alias(Score $s) {
    $v = 0;
    $ref =& $v;
    for ($i = 0; $i < 300; ++$i) {
        $v = $s->points($i, $i, $i, $ref) + 1;
    }
    echo $ref, "\n";
}
$a = new Score;
$b = new Shift;
foreach ([[$a,2], [$a,"2"], [$a,PHP_INT_MIN], [$b,2], [$b,-1], [$a,2]] as [$obj,$n]) {
    try { echo tally($obj, $n, 4096), "\n"; }
    catch (Throwable $e) { echo get_class($e), ' ', $e->getTrace()[0]['function'], "\n"; }
}
alias($a);
--EXPECT--
259708928
TypeError points
TypeError points
134262784
ArithmeticError points
259708928
300
