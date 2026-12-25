<?php
class Reg { static $items = []; static ?Reg $one = null; public $d = ['k' => 1]; static function i() { return self::$one ??= new static; } } class Sub extends Reg { static $own = ['a' => ['b' => 1]]; public $x; }
Reg::i()->d['self'] = Reg::i(); Sub::$items['o'] = new Sub; Sub::$items['o']->x = &Sub::$own['a'];
function st() { static $l = []; static $o; $o ??= new Sub; $l[] = count($l); $o->x = $l; return $o; } st();
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { Reg::$items['o']->x['b'] = 2; Reg::i()->d['k']++; st(); } if ($n == 2) { Reg::$one = null; Reg::i(); Sub::$items = []; } if ($n == 3) { unset(Sub::$items['o']->x); Sub::$own = null; st()->d = null; }
var_dump(Reg::$items, Reg::i(), Sub::$own, st());
