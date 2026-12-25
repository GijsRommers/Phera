<?php
class G { public $seen = []; function run($list) { try { foreach ($list as $k => $x) { $this->seen[] = $x; $got = yield $k => $x; if ($got) $this->seen[] = $got; } } finally { $this->seen[] = 'end'; echo 'fin '; } } }
$g = new G; $o = new stdClass; $fresh = [$g, 'run'];
Phera\snapshot();
$n = $_GET['n'];
$gen = $g->run([$o, 2, 3]); if ($n) { $gen->current(); $gen->send('sent'); } if ($n == 1) { foreach ($gen as $x) { echo $x, ' '; } } if ($n == 2) { $o->gen = $gen; } if ($n == 3) { unset($gen); }
echo count($g->seen), ' ', json_encode($g->seen), ' '; foreach ($fresh([1]) as $q) echo $q; var_dump($g);
