<?php
class Box { public $items; public $more; }
$shared = ['o' => new stdClass, 'deep' => ['x' => [new stdClass, 'y']]];
$a = new Box; $b = new Box; $a->items = $shared; $b->items = $shared; $b->more = $shared['deep']; $g = $shared;
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $a->items['o']->p = 1; $a->items['new'] = 1; }
if ($n == 2) { $b->items['deep']['x'][] = 'z'; $b->more['x'][0]->q = 2; $g[] = 5; }
if ($n == 3) { unset($a->items, $b->items, $b->more, $shared); $g['deep']['x'][0]->only = 1; }
var_dump($a, $b, $g);
