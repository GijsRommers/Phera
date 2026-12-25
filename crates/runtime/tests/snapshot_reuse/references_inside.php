<?php
class R { public $a = 1; public array $list = [1, 2, 3]; public ?R $peer = null; public int $typed = 1; }
$r = new R; $r->peer = new R; $alias = &$r->a; $r->peer->a = &$r->list; $t = &$r->peer->typed;
foreach ($r->peer->list as &$left) { $left *= 2; } unset($left);
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $alias = 'one'; $r->peer->a[] = 4; $t = '5'; }
if ($n == 2) { unset($alias); $r->a = 'free'; $r->list = []; }
if ($n == 3) { try { $t = 'no number'; } catch (TypeError $e) { echo $e->getMessage(), "\n"; } $r->peer = null; $t = 9; }
var_dump($r, $alias ?? null, $t);
