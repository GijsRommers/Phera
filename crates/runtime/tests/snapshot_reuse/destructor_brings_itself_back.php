<?php
class Phoenix { static $kept = []; public $lives = 0; public $friend; function __destruct() { $this->lives++; self::$kept[] = $this; echo 'back#', spl_object_id($this), ' '; } }
$p = new Phoenix; $p->friend = new stdClass; $p->friend->of = 'p'; $w = WeakReference::create($p); $q = new Phoenix; Phoenix::$kept[] = $q;
Phera\snapshot();
$n = $_GET['n'];
if ($n) { $p = null; echo count(Phoenix::$kept), $w->get()->lives, ' '; }
if ($n > 1) { Phoenix::$kept[1]->friend->of = 'changed'; Phoenix::$kept = []; var_dump($w->get()); }
if ($n == 3) { $z = new Phoenix; $z = null; $q = null; }
var_dump(Phoenix::$kept, $w->get()?->lives);
