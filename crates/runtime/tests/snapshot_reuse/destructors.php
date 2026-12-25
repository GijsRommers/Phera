<?php
class D { public $o; function __construct(public $name) {} function __destruct() { global $log; echo "~{$this->name}#", spl_object_id($this), ' '; $log[] = $this->name; if ($this->o) $this->o->touched = $this->name; } }
$a = new D('a'); $b = new D('b'); $c = new D('c'); $a->o = $b; $b->o = new stdClass; $holder = new stdClass; $holder->d = new D('held'); $holder->list = [new D('in list')];
$log = [];
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $b = null; $a = null; echo 'cut '; }
if ($n == 2) { $holder->list = []; $new = new D('new'); $c->name = 'renamed'; }
if ($n == 3) { $holder = null; $c = null; $x = new D('x'); exit('exit '); }
echo json_encode($log), ' '; var_dump($a);
