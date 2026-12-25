<?php
class I { public $t = []; public $u; } $i = new I; $i->t = ['a' => ['b' => ['c' => new I]], 'e' => [[new I]]]; $j = new I; $j->u = $i;
Phera\snapshot();
$n = $_GET['n'];
$t = $i->t['a']['b']; $e = $i->t['e']; if ($n == 1) { $t['c']->u = 'through a copy'; $t['x'] = 1; } if ($n == 2) { $x = &$i->t['a']['b']; $x['new'] = $t; $x['c']->t = $e; } if ($n == 3) { $j->t = $t; $e[0][0]->u = count($e); }
var_dump($i, $j, $t, $e);
