<?php
class D { static $all = []; function __construct(public $n) {} function __destruct() { if ($this->n !== 'keep') echo $this->n, ' '; if ($this->n == 'keep') self::$all[] = $this; } }
$x = new D('keep'); $x = null; $list = [new D(1), new D(2), new D(3)]; $cyc = new D('cycle'); $cyc->me = $cyc; $z = new D('late'); $cyc2 = new D('cycle2'); $cyc2->me = [$cyc2];

Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { D::$all = []; echo 'no second time '; }
if ($n == 2) { unset($cyc2); gc_collect_cycles(); }
if ($n == 3) { $list[1] = $list[0]; $list[] = new D(4); $list = null; }
echo '. ';
