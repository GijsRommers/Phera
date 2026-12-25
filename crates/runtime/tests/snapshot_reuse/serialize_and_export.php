<?php
class Z { public $a = [1]; protected $b; private $c = 'c'; public $n; function __construct($n) { $this->b = $n; } function __serialize(): array { $this->n++; return ['a' => $this->a, 'b' => $this->b]; } function __unserialize(array $d): void { [$this->a, $this->b] = [$d['a'], $d['b']]; } } $z = new Z(new Z(null)); $z->a['z'] = $z; $text = serialize($z);
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $u = unserialize($text); $u->a[] = 5; var_dump($u); } if ($n == 2) { echo serialize($z); $z = unserialize(serialize($z)); } if ($n == 3) { $c = (array) $z; $c['a'][] = 1; foreach ($z as $k => &$v) { $v = $k; } unset($v); }
var_dump($z); echo json_encode($n == 3 ? $z : $z->n), md5($text);
