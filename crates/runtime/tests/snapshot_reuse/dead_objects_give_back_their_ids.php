<?php
class Node { public $next = null; function __construct(public $v) {} }
$list = null; for ($i = 0; $i < 6; $i++) { $m = new Node($i); $m->next = $list; $list = $m; }
$keep = $list->next->next; unset($m);
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $list = null; }
if ($n == 2) { $list->next = null; $a = new Node('a'); $b = new Node('b'); }
if ($n == 3) { $keep = null; $list->next->next->next = null; }
$new = []; for ($i = 0; $i < 4; $i++) { $o = new Node("new$i"); $new[] = $o; echo spl_object_id($o), ' '; }
for ($p = $list; $p; $p = $p->next) echo $p->v, '#', spl_object_id($p), ' ';
for ($p = $keep; $p; $p = $p->next) echo $p->v, '#', spl_object_id($p), ' ';
