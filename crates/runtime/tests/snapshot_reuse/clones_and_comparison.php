<?php
class C { public $o; public $a = []; public int $n = 0; function __clone() { $this->n++; } } $c = new C; $c->o = new C; $c->a = [$c->o, ['z' => $c->o]]; $d = clone $c;
Phera\snapshot();
$n = $_GET['n'];
$e = clone $c; if ($n == 1) { $e->a[1]['z']->n = 50; $e->a[] = 1; } if ($n == 2) { $c->a = $e->a; $c->a[0] = clone $c->a[0]; $c->n = 8; } if ($n == 3) { $d->o = $e; unset($c); }
var_dump($c ?? 0, $d, $e, ($c ?? 0) == $d, spl_object_id($e));
