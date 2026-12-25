<?php
class B { public $l = []; public $name; } $a = new B; $b = new B; for ($i = 0; $i < 5; $i++) { $o = new B; $o->name = $i; $a->l[] = $o; } unset($o);
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { while ($a->l) $b->l[] = array_shift($a->l); } if ($n == 2) { $b->l = $a->l; $a->l = []; $b->l[2]->l[] = $b->l[3]; unset($b->l[3]); } if ($n == 3) { [$a->l, $b->l] = [$b->l, $a->l]; $b->l[4]->name = $a; }
var_dump($a, $b, spl_object_id(new B));
