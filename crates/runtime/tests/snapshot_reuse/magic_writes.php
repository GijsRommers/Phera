<?php
class M implements ArrayAccess, IteratorAggregate, Countable { private $d = []; function __set($k, $v) { $this->d[$k] = $v; } function &__get($k) { if (!isset($this->d[$k])) $this->d[$k] = null; return $this->d[$k]; } function __isset($k) { return isset($this->d[$k]); } function __unset($k) { unset($this->d[$k]); }
 function offsetExists($k): bool { return isset($this->d[$k]); } function offsetGet($k): mixed { return $this->d[$k]; } function offsetSet($k, $v): void { if ($k === null) $this->d[] = $v; else $this->d[$k] = $v; } function offsetUnset($k): void { unset($this->d[$k]); } function getIterator(): Iterator { return new ArrayIterator($this->d); } function count(): int { return count($this->d); } }
$m = new M; $m->a = new M; $m->a->b = [1]; $m['c'] = $m->a; $m[] = 'x';
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $m->a->b[] = 2; $m['c']['d'] = $n; } if ($n == 2) { unset($m->a, $m['c']); $m->z['y']['x'] = 1; } if ($n == 3) { foreach ($m as $k => $v) { if ($v instanceof M) $v->seen = $k; } }
var_dump($m, count($m));
