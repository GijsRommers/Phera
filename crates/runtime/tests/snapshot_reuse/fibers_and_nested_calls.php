<?php
class W { public $jobs = []; public $done = 0; function add($f) { $this->jobs[] = $f; return $this; } function run() { foreach ($this->jobs as $k => $j) { $this->done += $j($this); unset($this->jobs[$k]); } } } $w = new W; $w->add(fn($w) => 1)->add(function ($w) { return count($w->jobs); });
Phera\snapshot();
$n = $_GET['n'];
if ($n) { $f = new Fiber(function () use ($w) { $w->run(); Fiber::suspend($w->done); $w->add(fn($w) => 5); return $w; }); echo $f->start(); if ($n > 1) $f->resume(); if ($n == 3) { $f->getReturn()->run(); } } if ($n == 2) { $w->add($w->run(...)); }
echo $w->done, count($w->jobs), ' ', json_encode($w), spl_object_id(new W);
