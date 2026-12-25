<?php
class Item { public $v; public $w = 1; function __construct($v) { $this->v = $v; } }
$bag = [new Item('one'), new Item('two'), new Item('three')];
Phera\snapshot();
$n = $_GET['n'];
if ($n) { for ($i = 0; $i < 50; $i++) { unset($bag[1]); $bag[1] = new Item("again$i"); $bag[1]->w = $n; } }
if ($n == 2) { $t = $bag[0]; $bag[0] = $bag[2]; $bag[2] = $t; }
if ($n == 3) { $bag = array_reverse($bag); $bag[] = clone $bag[0]; }
var_dump($bag);
