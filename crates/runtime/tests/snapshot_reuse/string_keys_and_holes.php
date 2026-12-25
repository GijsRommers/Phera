<?php
class HH { public $m = []; } $h = new HH; for ($i = 0; $i < 12; $i++) $h->m["k$i"] = $i % 2 ? new HH : [new HH]; unset($h->m['k1'], $h->m['k4'], $h->m['k11']); $l = [new HH, new HH, new HH, new HH]; unset($l[1]); $h->l2 = $l; 
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $h->m['k2'][0]->m = 'x'; $h->m['k1'] = 'back'; $l[] = 'five'; } if ($n == 2) { unset($h->m['k3'], $h->m['k0']); $h->l2[] = new HH; } if ($n == 3) { ksort($h->m); $h->m = array_filter($h->m, 'is_object'); }
var_dump($h, $l);
