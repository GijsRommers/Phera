<?php
class Leaf { public int $n = 1; public string $s = 'a'; public array $list = ['x' => [1, 2]]; }
class Tree { public Leaf $leaf; public ?Leaf $spare = null; function __construct(public string $name) { $this->leaf = new Leaf; } }
$tree = new Tree('t'); $same = $tree->leaf;
Phera\snapshot();
$n = $_GET['n'];
if ($n == 1) { $tree->leaf->s .= 'b'; $tree->leaf->list['x'][] = 3; }
if ($n == 2) { $tree->leaf->n++; }
if ($n == 3) { $tree->leaf = new Leaf; $tree->spare = $same; $same->s = 'gone'; }
var_dump($tree, $same === $tree->leaf, spl_object_id($same), new Leaf);
