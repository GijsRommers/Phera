<?php
class L { public int $a = 1; public ?object $o = null; public array $l = []; function __construct() { $this->a = 5; } }
$r = new ReflectionClass(L::class); $dep = new stdClass; $dep->n = 0;
$ghost = $r->newLazyGhost(function (L $l) use ($dep) { $dep->n++; $l->__construct(); $l->o = $dep; });
$proxy = $r->newLazyProxy(function (L $l) use ($dep) { $dep->n += 10; $x = new L; $x->o = $dep; return $x; });
$done = $r->newLazyGhost(function (L $l) { $l->a = 77; }); $done->a; $holder = [$ghost, $proxy, $done];
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { echo $ghost->a, $dep->n; $ghost->l[] = $n; } if ($n == 2) { $proxy->a = 9; echo $dep->n; $done->l[] = 2; } if ($n == 3) { $r->markLazyObjectAsInitialized($ghost); $holder[1]->o->n = 'n'; }
var_dump($r->isUninitializedLazyObject($ghost), $r->isUninitializedLazyObject($proxy), $done, $dep, spl_object_id(new stdClass)); if ($n) var_dump($ghost, $proxy);
