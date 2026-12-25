<?php
class Q { public $r; public $l; } $q = new Q; $v = ['in' => new Q]; $q->r = &$v; $w = [&$q->l, 'k' => &$v['in']]; $q->l = [1]; $GLOBALS['dyn'] = &$w[0]; function g() { global $q, $dyn; $dyn[] = count($dyn); return $q; }
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { g(); $v['in']->r = 'set'; } if ($n == 2) { $w['k'] = new stdClass; $q->r['more'] = 1; } if ($n == 3) { unset($v, $w); $q->r = 5; g(); }
var_dump($q, $v ?? 0, $w ?? 0, $dyn, spl_object_id(new Q));
