<?php
class A { public $b; public $self; public $data = []; }
$a = new A; $a->b = new A; $a->b->b = $a; $a->self = $a; $a->data = ['me' => $a, 'other' => [$a->b]];
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $a->data['other'][0]->data[] = 'changed'; }
if ($n == 2) { $a = null; echo gc_collect_cycles(), "\n"; $a = new A; }
if ($n == 3) { $x = new A; $x->self = $x; $x->b = $a; $a->self = $x; unset($x); }
echo gc_collect_cycles(), ' ', spl_object_id(new A), "\n"; var_dump($a);
