<?php
declare(strict_types=1);
require __DIR__ . '/driver.php';

class S {
    public int $i = 0; public float $f = 0.0; public string $s = '';
    function __construct(public int $a = 0, public float $b = 0.0) {}
    function takes(int $x): int { return $x; }
    function gives($x): int { return $x; }
    function fl(float $x): float { return $x; }
}
t('strict-float-from-int', function (int $n) { $o = new S; for ($i = 0; $i < $n; $i++) { $o->f = $i; } return gettype($o->f) . $o->f; });
t('strict-int-from-string', function (int $n) { $o = new S; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->i = '5'; } } return $o->i; });
t('strict-int-from-float', function (int $n) { $o = new S; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->i = 2.0; } } return $o->i; });
t('strict-string-from-int', function (int $n) { $o = new S; for ($i = 0; $i < $n; $i++) { if ($i == 2) { $o->s = $i; } } return $o->s; });
t('strict-param', function (int $n) { $o = new S; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->takes($i == 2 ? '5' : $i); } return $s; });
t('strict-param-float', function (int $n) { $o = new S; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->takes($i == 2 ? 2.0 : $i); } return $s; });
t('strict-float-param-int', function (int $n) { $o = new S; $s = 0; for ($i = 0; $i < $n; $i++) { $s = $o->fl($i); } return gettype($s) . $s; });
t('strict-return', function (int $n) { $o = new S; $s = 0; for ($i = 0; $i < $n; $i++) { $s += $o->gives($i == 2 ? '5' : $i); } return $s; });
t('strict-promoted', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new S($i, $i); $s += $o->a; } return $s . gettype($o->b); });
t('strict-promoted-bad', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new S($i == 2 ? '2' : $i); $s += $o->a; } return $s; });
echo "done\n";
