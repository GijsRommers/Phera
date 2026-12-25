<?php
class S { public $v = 0; public $list = []; function end() { $this->v++; $this->list[] = 'end'; echo 'end', $this->v, count($this->list), ' '; } }
$s = new S; $t = new S; register_shutdown_function([$s, 'end']); register_shutdown_function(function () use ($t) { $t->end(); $t->end(); });
Phera\snapshot();
$n = $_GET['n'];
if ($n) register_shutdown_function(function () use ($s) { echo 'mine'; $s->end(); });
if ($n == 2) throw new Exception(''); if ($n == 3) exit('bye ');
echo $s->v, $t->v, ' ';
