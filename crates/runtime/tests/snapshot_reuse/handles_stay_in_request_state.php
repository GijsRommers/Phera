<?php
class O { public $v = 1; public $cb; } $o = new O; $o->cb = fn() => $o->v; ob_start(function ($b) use ($o) { return strtoupper($b) . $o->v; });
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $o->v = 2; $GLOBALS['late'] = $o; } if ($n == 2) { ob_end_clean(); $f = new Fiber(function () use ($o) { $o->v++; Fiber::suspend($o); echo 'never'; }); $f->start(); } if ($n == 3) { $o->self = $o; $o->cb = null; set_error_handler(fn() => $o); }
echo 'v', $o->v, ' ', spl_object_id($o), ' ', spl_object_id(new O), ' ';
