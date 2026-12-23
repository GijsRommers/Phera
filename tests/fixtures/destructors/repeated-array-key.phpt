--TEST--
A value under a repeated key goes when it is overwritten
--FILE--
<?php
set_error_handler(function($n,$m){ echo "warn: $m\n"; return true; });
class D { function __construct(public $n) {} function __destruct() { echo "~{$this->n}\n"; } }
class O { public $hs=[4]; public $p=[];
 function a($i){ $this->dyn[$i] = ['k' => new D('a'), 'k' => ($this->hs ?? 0)]; }
 function b($i){ $this->dyn[$i] = ['k' => new D('b'), 'k' => 0]; }
 function c($i){ $x = ['k' => new D('c'), 'k' => 0]; echo "after\n"; }
 function d($i){ $x = ['k' => new D('d'), 'k' => ($this->hs ?? 0)]; echo "after\n"; }
 function e($i){ $this->dyn2 = ['k' => new D('e'), 'k' => 0]; }
 function f($i){ $this->p[$i] = ['k' => new D('f'), 'k' => $u]; }
 function g($i){ $this->p[$i] = ['k' => new D('g'), 'k' => ($this->hs ?? 0), 'z' => $u]; }
 function h($i){ $this->dyn3[$i][] = [new D('h'), 0 => 5]; }
 function i($i){ $this->p[$i] = [new D('i'), 0 => 5][$u]; }
}
foreach (range('a','i') as $f) { echo "== $f\n"; (new O)->$f(1); }
--EXPECT--
== a
~a
warn: Creation of dynamic property O::$dyn is deprecated
== b
~b
warn: Creation of dynamic property O::$dyn is deprecated
== c
~c
after
== d
~d
after
== e
~e
warn: Creation of dynamic property O::$dyn2 is deprecated
== f
warn: Undefined variable $u
~f
== g
~g
warn: Undefined variable $u
== h
~h
warn: Creation of dynamic property O::$dyn3 is deprecated
== i
~i
warn: Undefined variable $u
warn: Using null as an array offset is deprecated, use an empty string instead
warn: Undefined array key ""
