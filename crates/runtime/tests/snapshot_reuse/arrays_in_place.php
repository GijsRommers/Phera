<?php
class Bag { public array $l = [3, 1, 2]; public array $objs = []; public string $s = 'str'; function sort() { sort($this->l); usort($this->objs, fn($a, $b) => $b->i <=> $a->i); return $this; } }
$b = new Bag; foreach ([1, 3, 2] as $i) { $o = new stdClass; $o->i = $i; $b->objs[] = $o; } next($b->objs); $all = [$b, 'nested' => ['again' => [$b]]]; next($all);
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $b->sort(); $b->s[0] = 'X'; $b->s .= '!'; } if ($n == 2) { array_push($b->l, 9); array_pop($b->objs)->i = 'popped'; array_walk($b->l, function (&$v) { $v = "v$v"; }); next($b->objs); }
if ($n == 3) { foreach ($b->objs as $k => &$v) { $v = clone $v; $v->i = -1; } array_splice($all, 0, 1); $all['nested']['again'][0]->l = []; }
var_dump($b, $all, current($b->objs), key($all));
