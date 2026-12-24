<?php
class N { public $d; public $n; } $deep = 'bottom'; for ($i = 0; $i < 90; $i++) $deep = [$deep, $i % 30 ? 0 : new N]; $root = new N; $root->d = $deep; $chain = null; for ($i = 0; $i < 2000; $i++) { $c = new N; $c->n = $chain; $c->d = $i; $chain = $c; }
Phera\snapshot();
$n = $_GET['n'];
function bottom(&$a, $v) { $p = &$a; while (is_array($p[0])) $p = &$p[0]; $p[0] = $v; } if ($n == 1) bottom($root->d, 'one'); if ($n == 2) { $c = $chain; for ($i = 0; $i < 1000; $i++) $c = $c->n; $c->n = null; $c->d = 'cut'; } if ($n == 3) { $root->d = null; $chain->d = 'top'; }
$x = $root->d; while (is_array($x)) { if (is_object($x[1])) echo spl_object_id($x[1]), ' '; $x = $x[0]; } echo $x, ' '; $len = 0; $sum = 0; for ($c = $chain; $c; $c = $c->n) { $len++; $sum += (int) $c->d; $last = $c->d; } echo $len, ' ', $sum, ' ', $last, ' ', spl_object_id(new N), ' ', spl_object_id($chain);
