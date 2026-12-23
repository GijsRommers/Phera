<?php
// define(), compact() and friends with arguments PHP refuses, converts or
// warns about, without and with an error handler; and the traces of the
// Reflection methods that call a function.
class S1 { function __toString() { echo "ts\n"; return 'abc'; } } class S2 {} enum En { case A; }
function tr($e) { echo get_class($e), ': ', $e->getMessage(), "\n"; foreach ($e->getTrace() as $f) echo '  ', $f['function'], '/', count($f['args'] ?? []), '/', $f['line'] ?? '-', "\n"; }
function r($f) { try { var_dump($f()); } catch (Throwable $e) { tr($e); } }
function all($s, $n) {
r(fn() => define('ONE')); r(fn() => define()); r(fn() => define('TWO', 1, true)); r(fn() => define('TWO3', 1, false)); r(fn() => define('T', 1, 2, 3));
r(fn() => define(new S1, 5)); r(fn() => constant('abc')); r(fn() => define(new S2, 5)); r(fn() => define(null, 5)); r(fn() => define(12, 5)); r(fn() => constant('12')); r(fn() => define([], 5)); r(fn() => define(En::A, 5)); r(fn() => define(1.5, 5)); r(fn() => define('T4', 1, []));
r(fn() => function_exists(new S1)); r(fn() => defined(new S1)); r(fn() => constant(new S1)); r(fn() => function_exists(new S2)); r(fn() => function_exists(null)); r(fn() => define('X::Y', 1)); r(fn() => define('ONE1', [1, new S2]));  r(fn() => define('T9', 1, 'x'));
$a = 1; $b = 2; $x = [&$n, 'a'];
r(function () { $a = 1; $b = 2; return compact('a', 5, ['b', 1.5, [true, null, new S2]], new S1, 'no'); });
r(function () { $a = 1; $n = 'a'; $l = [&$n, 'zz']; return compact($l, $n); });
r(function () { $a = 1; $l = ['a']; $l[] = &$l; return compact('a', $l); });
r(function () { $a = 1; $l = ['a']; return compact($l, $l, [$l, $l]); });
r(function () { return compact(STDIN); });
r(fn() => forward_static_call_array(function ($a) { return $a; }, [1])); r(fn() => forward_static_call(function ($a) { return $a; }, 1)); r(fn() => forward_static_call_array('nope', [1]));
r(fn() => forward_static_call_array(['S9', 'st'], [1]));
r(fn() => preg_replace_callback_array(['/a/' => function (int $x) {}], 'a'));
}
class S9 { static function st($x) { return static::class . $x; } } class S10 extends S9 { static function go() { r(fn() => forward_static_call_array(['S9', 'st'], [1])); r(fn() => forward_static_call(['S9', 'st'], [1])); } }
S10::go();
all('', ''); set_error_handler(function ($n, $m) { echo "h: $m"; foreach (array_slice(debug_backtrace(), 1, 2) as $f) echo ' ', $f['function'], '/', count($f['args'] ?? []); echo "\n"; }); all('', '');
class Base { protected int $n = 1; function im(int $x) { throw new LogicException; } static function st(int $x) { throw new LogicException; } function __construct(int $a = 1) { if ($a == 7) throw new LogicException; } }
class Kid extends Base { protected ?int $tp = 3; }
function shown($f) { try { var_dump($f()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; foreach ($e->getTrace() as $f) echo '  ', $f['function'], '/', count($f['args'] ?? []), '/', $f['line'] ?? '-', "\n"; } }
$k = new Kid; $m = new ReflectionMethod('Base', 'im'); $s = new ReflectionMethod('Base', 'st'); $c = new ReflectionClass('Kid');
foreach ([1, 'x'] as $v) {
shown(fn() => $m->invoke($k, $v));
shown(fn() => $m->invokeArgs($k, [$v]));
shown(fn() => $s->invoke(null, $v));
shown(fn() => $s->invokeArgs(null, [$v]));
shown(fn() => $s->invokeArgs(null, ['a' => $v]));
shown(fn() => $c->newInstance($v === 1 ? 7 : $v));
shown(fn() => $c->newInstanceArgs([$v === 1 ? 7 : $v]));
shown(fn() => (new ReflectionFunction('shown'))->invoke());
shown(fn() => (new ReflectionFunction(fn(int $x) => throw new LogicException))->invoke($v));
shown(fn() => (new ReflectionFunction(fn(int $x) => throw new LogicException))->invokeArgs([$v]));
shown(fn() => (new ReflectionFunction('strlen'))->invoke([]));
}
$r = $c->getProperty('tp');
foreach ([4, 'x', '5', [], null, new Kid, 1.5] as $v) shown(function () use ($r, $k, $v) { $r->setRawValue($k, $v); return $r->getValue($k); });
shown(function () use ($r, $k) { $r->setRawValue(new Base, 1); });
$r = $c->getProperty('n'); shown(function () use ($r, $k) { $r->setRawValue($k, 4); return $r->getRawValue($k); });
