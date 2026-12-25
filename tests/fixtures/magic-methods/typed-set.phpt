--TEST--
__set with a typed value converts or refuses what is assigned
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class A { public $g = []; function __set($n, int $v) { $this->g[$n] = $v; } function __unset($n) { throw new Exception("u$n"); } }
function attempt($l, $f) { try { echo $l, ': ', json_encode($f()), "\n"; } catch (Throwable $e) { echo $l, ': ', get_class($e), ' ', $e->getMessage(), ' @', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; } }
attempt('string', function () { $a = new A; $a->p = 'x'; });
attempt('numeric', function () { $a = new A; $a->p = '5'; return $a->g; });
attempt('float', function () { $a = new A; $a->p = 5.5; return $a->g; });
attempt('null', function () { $a = new A; $a->p = null; });
attempt('loop', function () { $a = new A; foreach ([1, 2, 'z'] as $v) $a->p = $v; });
attempt('coalesce', function () { $a = new A; $a->p ??= 'x'; });
attempt('dynamic', function () { $a = new A; $n = 'dyn'; $a->$n = []; });
attempt('in map', function () { $a = new A; array_map(function ($x) use ($a) { $a->q = $x; }, ['no']); });
attempt('unset', function () { $a = new A; unset($a->zz); });
attempt('reflection', function () { $a = new A; $p = new ReflectionProperty($a, 'g'); $p->setValue($a, [1]); return $a->g; });
class S { function __set($n, string $v) { echo "[$v]"; } }
class Text { function __toString() { return 'text'; } }
attempt('stringable', function () { $s = new S; $s->x = new Text; $s->y = 12; $s->z = new stdClass; });
--EXPECT--
string: string: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 5 @3
#0 FILE(5): A->__set('p', 'x')
#1 FILE(4): {closure:FILE:5}()
#2 FILE(5): attempt('string', Object(Closure))
#3 {main}
numeric: {"p":5}
float: 
Deprecated: Implicit conversion from float 5.5 to int loses precision in FILE on line 3
{"p":5}
null: null: TypeError A::__set(): Argument #2 ($v) must be of type int, null given, called in FILE on line 8 @3
#0 FILE(8): A->__set('p', NULL)
#1 FILE(4): {closure:FILE:8}()
#2 FILE(8): attempt('null', Object(Closure))
#3 {main}
loop: loop: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 9 @3
#0 FILE(9): A->__set('p', 'z')
#1 FILE(4): {closure:FILE:9}()
#2 FILE(9): attempt('loop', Object(Closure))
#3 {main}
coalesce: coalesce: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 10 @3
#0 FILE(10): A->__set('p', 'x')
#1 FILE(4): {closure:FILE:10}()
#2 FILE(10): attempt('coalesce', Object(Closure))
#3 {main}
dynamic: dynamic: TypeError A::__set(): Argument #2 ($v) must be of type int, array given, called in FILE on line 11 @3
#0 FILE(11): A->__set('dyn', Array)
#1 FILE(4): {closure:FILE:11}()
#2 FILE(11): attempt('dynamic', Object(Closure))
#3 {main}
in map: in map: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 12 @3
#0 FILE(12): A->__set('q', 'no')
#1 [internal function]: {closure:{closure:FILE:12}:12}('no')
#2 FILE(12): array_map(Object(Closure), Array)
#3 FILE(4): {closure:FILE:12}()
#4 FILE(12): attempt('in map', Object(Closure))
#5 {main}
unset: unset: Exception uzz @3
#0 FILE(13): A->__unset('zz')
#1 FILE(4): {closure:FILE:13}()
#2 FILE(13): attempt('unset', Object(Closure))
#3 {main}
reflection: [1]
stringable: [text][12]stringable: TypeError S::__set(): Argument #2 ($v) must be of type string, stdClass given, called in FILE on line 17 @15
#0 FILE(17): S->__set('z', Object(stdClass))
#1 FILE(4): {closure:FILE:17}()
#2 FILE(17): attempt('stringable', Object(Closure))
#3 {main}
