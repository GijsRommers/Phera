<?php
class E { public $a; public $b; public $c; public $d; public $e; public $f = 'f'; } $es = []; for ($i = 0; $i < 40; $i++) { $e = new E; $e->a = $i; $e->b = [$i, 'x' => $es[$i - 1] ?? null]; $e->c = $es[intdiv($i, 2)] ?? $e; $es[] = $e; }
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) foreach ($es as $e) { $e->d = $e->c; $e->b['x'] = null; } if ($n == 2) { foreach ($es as $k => $e) if ($k % 3 == 0) { $es[$k] = clone $e; $e->a = 'old'; } } if ($n == 3) { $es = [$es[39]]; }
unset($e); $h = hash_init('crc32b'); $walk = function ($e, $d) use (&$walk, $h) { if (!$e || $d > 6) return; hash_update($h, spl_object_id($e) . json_encode($e->a) . $e->f . isset($e->d)); $walk($e->b['x'], $d + 1); $walk($e->c, $d + 1); }; foreach ($es as $e) $walk($e, 0); echo hash_final($h), ' ', spl_object_id(new E);
