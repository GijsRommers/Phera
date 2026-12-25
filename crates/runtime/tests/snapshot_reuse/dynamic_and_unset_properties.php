<?php
#[AllowDynamicProperties] class Dyn { public $a = 1; public int $t = 2; public $o; function __get($k) { return "get $k"; } }
$s = new stdClass; $s->{'1'} = 'one'; $s->list = [new stdClass]; $d = new Dyn; $d->extra = $s; unset($d->a, $d->t); $e = new Dyn; $e->o = $d; $cast = (object)['x' => $e, 'y' => [1]];
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $s->list[0]->deep = 1; $d->a = 'back'; } if ($n == 2) { unset($s->list, $d->extra, $e->o); $cast->z = 1; } if ($n == 3) { $d->t = 4; $e->a = $s; $e->more = [$e]; unset($cast->y); }
var_dump($s, $d, $e, $cast, $d->a, $d->t, isset($d->extra));
