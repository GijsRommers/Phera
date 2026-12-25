<?php
class K { public $v = 0; } class V { public $k; public $n = 1; }
$map = new WeakMap; $k1 = new K; $k2 = new K; $k3 = new K; $second = new WeakMap;
$map[$k1] = 'text'; $map[$k2] = new V; $map[$k3] = [1, [2]]; $second[$k1] = new V; $second[$k1]->k = $k2; $second[$map] = 'map';
$ref = WeakReference::create($k3); $gone = WeakReference::create(new K);
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $map[$k2]->n++; $map[$k1] = 'other'; unset($map[$k3]); }
if ($n == 2) { $k1 = null; $k3 = null; $new = new K; $map[$new] = 'new'; }
if ($n == 3) { $map = new WeakMap; $map[$k1] = 'fresh'; $k2 = null; }
echo count($map), count($second), ' '; foreach ($map as $k => $v) { echo spl_object_id($k), '=>', json_encode($v), ' '; }
foreach ($second as $k => $v) { echo get_class($k), spl_object_id($k), '=>', json_encode($v), ' '; }
var_dump($ref->get(), $gone->get(), $k1 && isset($map[$k1]), WeakReference::create($k1 ?? $map) === WeakReference::create($k1 ?? $map));
