--TEST--
unset() of an element while an object has a destructor
--FILE--
<?php
// Removing elements while an object with a destructor is alive.
class D { function __construct(public $n, public $child = null) {} function __destruct() { echo "~{$this->n} "; foreach (debug_backtrace() as $f) echo $f['function'], ':', $f['line'] ?? '-', ' '; echo "\n"; } }
class Env { public $resolving = []; private array $deep = ['a' => ['b' => 1]]; public static $pool = []; public ?D $d = null;
  function env($k, $v) { $this->resolving[$k] = $v; try { return count($this->resolving); } finally { unset($this->resolving[$k]); echo "after $k\n"; } }
  function deep($a, $b) { unset($this->deep[$a][$b]); unset($this->deep['no'][$b]); return $this->deep; }
  function throwing($k) { $this->resolving[$k] = new T($k); unset($this->resolving[$k]); echo "not reached\n"; } }
class T { function __construct(public $n) {} function __destruct() { throw new Exception("from ~{$this->n}"); } }
$keep = new D('keep');
for ($i = 0; $i < 3; $i++) {
  $e = new Env; echo $e->env('x', true), "\n"; echo $e->env('y', new D("prop$i")), "\n"; echo $e->env('z', [new D("a$i"), new D("b$i"), [new D("c$i")]]), "\n";
  $shared = new D("shared$i"); $e->env('s', $shared); echo "still\n"; $shared = null; echo "gone\n";
  var_dump($e->deep('a', 'b'), $e->deep('q', 'b'));
  $l = ['k' => new D("local$i"), 'm' => 1]; unset($l['k']); echo "local done\n"; unset($l['m'], $l['none']); var_dump($l);
  $l = [new D("nest$i", new D("inner$i"))]; $copy = $l; unset($l[0]); echo "copy holds\n"; unset($copy[0]); echo "none\n";
  Env::$pool['p'] = new D("static$i"); unset(Env::$pool['p']); echo "static done\n";
  $r = [1, new D("ref$i")]; $x = &$r[1]; unset($r[1]); echo "ref holds\n"; unset($x); echo "ref gone\n";
  $q = ['o' => new D("self$i")]; $q['o']->child = &$q; unset($q['o']); echo "cycle\n"; unset($q); gc_collect_cycles();
  try { $e->throwing("t$i"); } catch (Exception $x) { echo $x->getMessage(), ' line ', $x->getLine(), "\n"; } unset($x);
  $big = []; for ($j = 0; $j < 5; $j++) $big[$j] = new D("big$i$j"); foreach ($big as $j => $_) { if ($j % 2) unset($big[$j]); } unset($_); echo count($big), "\n"; $big = null;
  $re = []; $re['f'] = new class($re) { public $a; function __construct(&$a) { $this->a = &$a; } function __destruct() { echo 'keys ', implode(',', array_keys($this->a)), "\n"; $this->a['late'] = 1; } }; $re['g'] = 2; unset($re['f']); var_dump($re); unset($re);
  $w = WeakReference::create($o = new D("weak$i")); $h = [$o]; unset($o); unset($h[0]); var_dump($w->get());
}
echo "end\n";
--EXPECT--
after x
1
after y
~prop0 __destruct:11 
1
after z
~a0 __destruct:11 
~b0 __destruct:11 
~c0 __destruct:11 
1
after s
still
~shared0 __destruct:12 
gone
array(1) {
  ["a"]=>
  array(0) {
  }
}
array(1) {
  ["a"]=>
  array(0) {
  }
}
~local0 __destruct:14 
local done
array(0) {
}
copy holds
~nest0 __destruct:15 
~inner0 __destruct:15 
none
~static0 __destruct:16 
static done
ref holds
~ref0 __destruct:17 
ref gone
~self0 __destruct:18 
cycle
from ~t0 line 8
~big01 __destruct:20 
~big03 __destruct:20 
3
~big00 __destruct:20 
~big02 __destruct:20 
~big04 __destruct:20 
keys g
array(2) {
  ["g"]=>
  int(2)
  ["late"]=>
  int(1)
}
~weak0 __destruct:22 
NULL
after x
1
after y
~prop1 __destruct:11 
1
after z
~a1 __destruct:11 
~b1 __destruct:11 
~c1 __destruct:11 
1
after s
still
~shared1 __destruct:12 
gone
array(1) {
  ["a"]=>
  array(0) {
  }
}
array(1) {
  ["a"]=>
  array(0) {
  }
}
~local1 __destruct:14 
local done
array(0) {
}
copy holds
~nest1 __destruct:15 
~inner1 __destruct:15 
none
~static1 __destruct:16 
static done
ref holds
~ref1 __destruct:17 
ref gone
~self1 __destruct:18 
cycle
from ~t1 line 8
~big11 __destruct:20 
~big13 __destruct:20 
3
~big10 __destruct:20 
~big12 __destruct:20 
~big14 __destruct:20 
keys g
array(2) {
  ["g"]=>
  int(2)
  ["late"]=>
  int(1)
}
~weak1 __destruct:22 
NULL
after x
1
after y
~prop2 __destruct:11 
1
after z
~a2 __destruct:11 
~b2 __destruct:11 
~c2 __destruct:11 
1
after s
still
~shared2 __destruct:12 
gone
array(1) {
  ["a"]=>
  array(0) {
  }
}
array(1) {
  ["a"]=>
  array(0) {
  }
}
~local2 __destruct:14 
local done
array(0) {
}
copy holds
~nest2 __destruct:15 
~inner2 __destruct:15 
none
~static2 __destruct:16 
static done
ref holds
~ref2 __destruct:17 
ref gone
~self2 __destruct:18 
cycle
from ~t2 line 8
~big21 __destruct:20 
~big23 __destruct:20 
3
~big20 __destruct:20 
~big22 __destruct:20 
~big24 __destruct:20 
keys g
array(2) {
  ["g"]=>
  int(2)
  ["late"]=>
  int(1)
}
~weak2 __destruct:22 
NULL
end
~keep __destruct:- 
