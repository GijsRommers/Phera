--TEST--
A return in a switch frees its subject first
--FILE--
<?php
// PHP frees the subject of a switch before the variables, and before a finally
// block around it.
error_reporting(E_ALL & ~E_NOTICE);
class D { static $n = 0; public $i; function __construct($x = 0) { $this->i = ++self::$n; } function __destruct() { echo "~$this->i "; } }
function a($x) { switch (new D) { case null: return 5; default: return (array) $x; } }
function b($x) { switch (new D) { default: return (array) $x; } yield 1; }
function c($x) { switch (new D) { default: return (array) $x; } $m = yield 1; }
function d($x) { $l = new D; switch (new D) { default: return 1; } yield 1; }
function f($x) { $l = new D; foreach ([new D] as $q) { $q = 1; return 1; } yield 1; }
function g($x) { $l = new D; foreach ([new D] as $q) { $q = 1; switch (new D) { default: return 1; } } yield 1; }
function h($x, $u) { switch (new D((false ?: $u))) { case ($x < 1): static $s = 1; case null: return (array) ($x); break; default: $u = 1; } yield 1; }
function i($x) { $l = new D; switch (new D) { default: return; } yield 1; }
function j($x) { $l = new D; switch (new D) { default: return $x; } yield 1; }
function k($x) { $l = new D; switch (new D) { default: return f2(); } yield 1; }
function l2($x) { $l = new D; switch (new D) { default: return new D; } yield 1; }
function f2() { echo 'f2 '; return 1; }
foreach (['a', 'b', 'c', 'd', 'f', 'g', 'h', 'i', 'j', 'k', 'l2'] as $f) {
    D::$n = 0; echo "$f: ";
    $r = $f(new D, null);
    if ($r instanceof Generator) { foreach ($r as $_); echo 'done '; $r = null; }
    $r = null; echo "\n";
}
function m1($x) { $l = new D; switch (new D) { default: return 1; } }
function m2($x) { $l = new D; switch (new D) { default: foreach ([new D] as $q) { $q = 1; return; } } }
function m3($x) { $l = new D; foreach ([new D] as $q) { $q = 1; switch (new D) { default: return $x; } } }
function m4($x) { $l = new D; try { switch (new D) { default: return new D; } } finally { echo 'finally '; } }
function m5($x) { $l = new D; try { foreach ([new D] as $q) { $q = 1; return 5; } } finally { echo 'finally '; } }
function m6($x) { $l = new D; switch (new D) { default: try { return 1; } finally { echo 'finally '; } } }
function m7($x) { $l = new D; switch (new D) { default: return f2(); } }
function m8($x) { $l = new D; foreach ([new D] as $q) { $q = 1; try { switch (new D) { default: try { return $l; } finally { echo 'inner '; } } } finally { echo 'outer '; } } }
function &m10($x) { $l = new D; static $s = 1; switch (new D) { default: return $s; } }
function m11($x) { $l = new D; while (true) { switch (new D) { case 1: case true: return $l; } } }
function m12($x) { $l = new D; try { yield 1; foreach ([new D] as $q) { $q = 1; switch (new D) { default: return 1; } } } finally { echo 'finally '; } }
function m13($x) { $l = new D; switch (new D) { default: return throw new Exception('x'); } }
class T { function __destruct() { throw new Exception('thrown'); } }
function m14($x) { $l = new D; try { switch (new T) { default: return 1; } } catch (Exception $e) { return 'caught ' . $e->getMessage(); } finally { echo 'finally '; } }
function m16($x) { $l = new D; foreach ((function () { try { yield new D; yield 2; } finally { echo 'closed '; } })() as $q) { try { return 1; } finally { echo 'finally '; } } }
foreach ([1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 16] as $f) {
    D::$n = 0; echo "m$f: ";
    try { $r = "m$f"(new D, null);
      if ($r instanceof Generator) { foreach ($r as $_); echo 'done ', $r->getReturn(); $r = null; }
      if (is_scalar($r)) echo $r, ' ';
    } catch (Exception $e) { echo get_class($e), ' '; $e = null; }
    $r = null; echo "\n";
}
--EXPECT--
a: ~2 ~1 
b: ~2 ~1 done 
c: ~2 ~1 done 
d: ~3 ~1 ~2 done 
f: ~3 ~1 ~2 done 
g: ~4 ~3 ~1 ~2 done 
h: ~2 ~1 done 
i: ~3 ~1 ~2 done 
j: ~3 ~2 done ~1 
k: f2 ~3 ~1 ~2 done 
l2: ~3 ~1 ~2 done ~4 
m1: ~3 ~1 ~2 1 
m2: ~4 ~3 ~1 ~2 
m3: ~4 ~3 ~2 ~1 
m4: ~3 finally ~1 ~2 ~4 
m5: ~3 finally ~1 ~2 5 
m6: finally ~3 ~1 ~2 1 
m7: f2 ~3 ~1 ~2 1 
m8: inner ~4 outer ~3 ~1 ~2 
m10: ~3 ~1 ~2 1 
m11: ~3 ~1 ~2 
m12: ~4 ~3 finally ~1 ~2 done 1
m13: ~3 ~2 Exception ~1 
m14: finally ~2 ~1 caught thrown 
m16: finally closed ~1 ~2 ~3 1
