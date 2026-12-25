<?php
class H { private array $store = []; public $v { get => $this->store['v'] ?? 'none'; set { $this->store['v'] = [$value, new stdClass]; } } public private(set) int $w = 1; function __construct(public readonly array $ro, public readonly ?H $in = null) {} function w() { $this->w += 5; return $this; } }
$h = new H(['r' => new stdClass], new H([1])); $h->v = 'set'; $h->in->w();
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $h->v = 'again'; $in = $h->ro['r']; $in->x = 1; } if ($n == 2) { $h->in->v = $h; $h->w(); } if ($n == 3) { try { $h->ro['n'] = 1; } catch (Error $e) { echo $e->getMessage(), "\n"; } $h = clone $h; }
var_dump($h, $h->v);
