<?php
class Service { public $log = []; private $hidden = 'h';
  function handler() { return function ($m) { $this->log[] = $m; return $this->hidden . count($this->log); }; }
  function method($x) { $this->log[] = "m$x"; return $x; } static function st($x) { return static::class . $x; }
  function __call($name, $a) { $this->log[] = $name; return $name; } }
$s = new Service; $count = 0; $config = ['a' => ['b' => $s]];
$f = ['this' => $s->handler(), 'use' => function ($x) use ($s, $config) { $config['a']['b']->log[] = $x; return count($s->log); },
  'ref' => function () use (&$count) { return ++$count; }, 'static' => function () { static $n = 0; return ++$n; },
  'fcc' => $s->method(...), 'magic' => $s->anything(...), 'st' => Service::st(...), 'fn' => fn($x) => $x . count($config['a']['b']->log),
  'bound' => Closure::bind(function () { return $this->hidden; }, $s, Service::class), 'len' => strlen(...)];
Phera\snapshot();
$n = $_GET['n'];
for ($i = 0; $i < $n; $i++) foreach ($f as $k => $g) echo $k, '=', json_encode($g(in_array($k, ['len']) ? 'abc' : $i)), ' ';
if ($n == 2) { unset($f['this'], $f['use']); $s->hidden2 = 1; }
echo $count, count($s->log), ' ', spl_object_id(function () {}), ' '; foreach ($f as $k => $g) echo $k, spl_object_id($g), ' ';
echo $f['static']('q'), $f['ref']('q'), $f['fn']('q');
