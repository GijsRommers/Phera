--TEST--
__set with a typed value checks it strictly in strict mode
--FILE--
<?php
declare(strict_types=1);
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
string: string: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 6 @4
#0 FILE(6): A->__set('p', 'x')
#1 FILE(5): {closure:FILE:6}()
#2 FILE(6): attempt('string', Object(Closure))
#3 {main}
numeric: numeric: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 7 @4
#0 FILE(7): A->__set('p', '5')
#1 FILE(5): {closure:FILE:7}()
#2 FILE(7): attempt('numeric', Object(Closure))
#3 {main}
float: float: TypeError A::__set(): Argument #2 ($v) must be of type int, float given, called in FILE on line 8 @4
#0 FILE(8): A->__set('p', 5.5)
#1 FILE(5): {closure:FILE:8}()
#2 FILE(8): attempt('float', Object(Closure))
#3 {main}
null: null: TypeError A::__set(): Argument #2 ($v) must be of type int, null given, called in FILE on line 9 @4
#0 FILE(9): A->__set('p', NULL)
#1 FILE(5): {closure:FILE:9}()
#2 FILE(9): attempt('null', Object(Closure))
#3 {main}
loop: loop: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 10 @4
#0 FILE(10): A->__set('p', 'z')
#1 FILE(5): {closure:FILE:10}()
#2 FILE(10): attempt('loop', Object(Closure))
#3 {main}
coalesce: coalesce: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 11 @4
#0 FILE(11): A->__set('p', 'x')
#1 FILE(5): {closure:FILE:11}()
#2 FILE(11): attempt('coalesce', Object(Closure))
#3 {main}
dynamic: dynamic: TypeError A::__set(): Argument #2 ($v) must be of type int, array given, called in FILE on line 12 @4
#0 FILE(12): A->__set('dyn', Array)
#1 FILE(5): {closure:FILE:12}()
#2 FILE(12): attempt('dynamic', Object(Closure))
#3 {main}
in map: in map: TypeError A::__set(): Argument #2 ($v) must be of type int, string given, called in FILE on line 13 @4
#0 FILE(13): A->__set('q', 'no')
#1 [internal function]: {closure:{closure:FILE:13}:13}('no')
#2 FILE(13): array_map(Object(Closure), Array)
#3 FILE(5): {closure:FILE:13}()
#4 FILE(13): attempt('in map', Object(Closure))
#5 {main}
unset: unset: Exception uzz @4
#0 FILE(14): A->__unset('zz')
#1 FILE(5): {closure:FILE:14}()
#2 FILE(14): attempt('unset', Object(Closure))
#3 {main}
reflection: [1]
stringable: stringable: TypeError S::__set(): Argument #2 ($v) must be of type string, Text given, called in FILE on line 18 @16
#0 FILE(18): S->__set('x', Object(Text))
#1 FILE(5): {closure:FILE:18}()
#2 FILE(18): attempt('stringable', Object(Closure))
#3 {main}
