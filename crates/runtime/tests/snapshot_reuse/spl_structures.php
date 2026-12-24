<?php
class P { public $x = 1; }
$p = new P; $store = new SplObjectStorage; $store[$p] = ['data' => $p]; $store[new P] = 2;
$ao = new ArrayObject(['p' => $p, 'n' => [1]]); $st = new SplStack; $st->push($p); $st->push('top'); $fx = SplFixedArray::fromArray([$p, 2, null]);
$h = new SplPriorityQueue; $h->insert($p, 5); $h->insert('low', 1); $it = new ArrayIterator([1, 2, 3]); $it->next(); $on = new ArrayObject($p);
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $store[$p] = 'changed'; $ao['p']->x = 2; $ao['n'][] = 2; $it->next(); $on['y'] = 5; }
if ($n == 2) { $st->pop(); $st->pop()->x = 'popped'; $fx[2] = new P; $h->extract(); $store->detach($p); }
if ($n == 3) { $store = null; $ao = null; $p->x = new P; $h->insert(new P, 9); }
var_dump($store, $ao, $st, $fx, count($h), $h->top(), $it->current(), $on, $p);
