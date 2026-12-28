--TEST--
An error handler that throws while a result is converted
--FILE--
<?php
// An error handler that throws during the check of a result: PHP refuses the result too, with that exception as the previous one.
set_error_handler(function ($n, $m) { throw new Exception($m); });
function i($v): int { return $v; } function n($v): ?int { return $v * 1.5; } function b($v): int|bool { return $v; } function u($v): int|string { return $v * 1.5; }
function f($v): int { try { return $v; } catch (Throwable $e) { echo 'inside ', get_class($e), ' '; throw $e; } finally { echo "finally "; } }
class C { function m($v): int { return $v; } static function s($v): int { return $v; } function __get($n): int { return 1.5; } function __invoke($v): int { return $v; } function __toString(): string { return 1.5; } }
$cl = function ($v): int { return $v; }; $ar = fn($v): int => $v;
function show($f) { try { var_dump($f()); } catch (Throwable $e) { do echo get_class($e), ': ', preg_replace('/closure:[^}]*/', 'closure', $e->getMessage()), ' @', $e->getLine(), ' ', implode('<', array_map(fn($f) => str_starts_with($f['function'], '{') ? 'closure' : $f['function'], $e->getTrace())), "\n"; while ($e = $e->getPrevious()); } }
$o = new C;
for ($r = 0; $r < 2; $r++) {
  foreach ([fn() => i(1.5), fn() => i('1.5'), fn() => n(3), fn() => b(1.5), fn() => u(3), fn() => f(1.5), fn() => $o->m(1.5), fn() => C::s(1.5), fn() => $o->x, fn() => $o(1.5), fn() => $cl(1.5), fn() => $ar(1.5), fn() => array_map('i', [1.5]), fn() => (string) $o, function () { i(1.5); }, function () { $x = i(1.5); return $x; }, fn() => i('x'), fn() => i([])] as $f) show($f);
}
--EXPECT--
TypeError: i(): Return value must be of type int, float returned @4 i<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<i<closure<show
TypeError: i(): Return value must be of type int, string returned @4 i<closure<show
Exception: Implicit conversion from float-string "1.5" to int loses precision @3 closure<i<closure<show
TypeError: n(): Return value must be of type ?int, float returned @4 n<closure<show
Exception: Implicit conversion from float 4.5 to int loses precision @3 closure<n<closure<show
TypeError: b(): Return value must be of type int|bool, float returned @4 b<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<b<closure<show
TypeError: u(): Return value must be of type string|int, float returned @4 u<closure<show
Exception: Implicit conversion from float 4.5 to int loses precision @3 closure<u<closure<show
inside TypeError finally TypeError: f(): Return value must be of type int, float returned @5 f<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<f<closure<show
TypeError: C::m(): Return value must be of type int, float returned @6 m<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<m<closure<show
TypeError: C::s(): Return value must be of type int, float returned @6 s<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<s<closure<show
TypeError: C::__get(): Return value must be of type int, float returned @6 __get<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<__get<closure<show
TypeError: C::__invoke(): Return value must be of type int, float returned @6 __invoke<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<__invoke<closure<show
TypeError: {closure}(): Return value must be of type int, float returned @7 closure<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<closure<closure<show
TypeError: {closure}(): Return value must be of type int, float returned @7 closure<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<closure<closure<show
TypeError: i(): Return value must be of type int, float returned @4 i<array_map<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<i<array_map<closure<show
string(3) "1.5"
TypeError: i(): Return value must be of type int, float returned @4 i<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<i<closure<show
TypeError: i(): Return value must be of type int, float returned @4 i<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<i<closure<show
TypeError: i(): Return value must be of type int, string returned @4 i<closure<show
TypeError: i(): Return value must be of type int, array returned @4 i<closure<show
TypeError: i(): Return value must be of type int, float returned @4 i<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<i<closure<show
TypeError: i(): Return value must be of type int, string returned @4 i<closure<show
Exception: Implicit conversion from float-string "1.5" to int loses precision @3 closure<i<closure<show
TypeError: n(): Return value must be of type ?int, float returned @4 n<closure<show
Exception: Implicit conversion from float 4.5 to int loses precision @3 closure<n<closure<show
TypeError: b(): Return value must be of type int|bool, float returned @4 b<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<b<closure<show
TypeError: u(): Return value must be of type string|int, float returned @4 u<closure<show
Exception: Implicit conversion from float 4.5 to int loses precision @3 closure<u<closure<show
inside TypeError finally TypeError: f(): Return value must be of type int, float returned @5 f<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<f<closure<show
TypeError: C::m(): Return value must be of type int, float returned @6 m<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<m<closure<show
TypeError: C::s(): Return value must be of type int, float returned @6 s<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<s<closure<show
TypeError: C::__get(): Return value must be of type int, float returned @6 __get<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<__get<closure<show
TypeError: C::__invoke(): Return value must be of type int, float returned @6 __invoke<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<__invoke<closure<show
TypeError: {closure}(): Return value must be of type int, float returned @7 closure<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<closure<closure<show
TypeError: {closure}(): Return value must be of type int, float returned @7 closure<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<closure<closure<show
TypeError: i(): Return value must be of type int, float returned @4 i<array_map<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<i<array_map<closure<show
string(3) "1.5"
TypeError: i(): Return value must be of type int, float returned @4 i<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<i<closure<show
TypeError: i(): Return value must be of type int, float returned @4 i<closure<show
Exception: Implicit conversion from float 1.5 to int loses precision @3 closure<i<closure<show
TypeError: i(): Return value must be of type int, string returned @4 i<closure<show
TypeError: i(): Return value must be of type int, array returned @4 i<closure<show
