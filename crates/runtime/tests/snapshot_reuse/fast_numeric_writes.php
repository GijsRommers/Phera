<?php
class Numbers { public int $i = 5; public float $f = 1.5; public int $unset; public ?int $null = null; public bool $b = false;
  function bump() { $this->i++; $this->f *= 2; $this->i += 10; return $this; } function init() { $this->unset = 7; } }
class Wide { public int $a = 1; public int $b = 2; public int $c = 3; public int $d = 4; public int $e = 5; public float $f = 6.0; public ?Numbers $g = null; }
$x = new Numbers; $w = new Wide; $w->g = $x; $w2 = new Wide;
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { for ($i = 0; $i < 300; $i++) { $x->i++; $w->e += 2; $w2->f += 0.5; } }
if ($n == 2) { $x->bump()->init(); $w->f = -0.0; }
if ($n == 3) { $x->b = true; $x->null = 3; $w2->a = PHP_INT_MAX; $w2->a--; }
var_dump($x, $w, $w2);
