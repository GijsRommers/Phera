--TEST--
Loading a class from callbacks, generators, fibers, handlers and destructors
--FILE--
<?php
spl_autoload_register(function ($name) {
    $callers = array_map(fn ($f) => preg_replace('/:.*?(\d+)}/', ':$1}', $f['function']) . '@' . ($f['line'] ?? '-'), debug_backtrace());
    echo "<$name ", implode(' ', $callers), "> ";
    if (str_contains($name, 'Suspend') && Fiber::getCurrent()) echo Fiber::suspend("in $name"), ' ';
    eval("class $name { const C = 1; static function f(\$x = 0) { return \$x + 1; } function __destruct() { new {$name}Gone; } }"
        . (str_ends_with($name, 'Gone') ? '' : " class {$name}Gone {}"));
});
function line() { echo "\n"; }
echo json_encode(array_map(function ($x) { $y = A1::C; return $x + $y; }, [1, 2])); line();
echo json_encode(array_map(fn ($x) => A2::f($x), [1, 2])); line();
$list = [3, 1, 2]; usort($list, function ($a, $b) { return ($a <=> $b) * A5::C; }); echo json_encode($list); line();
echo array_reduce([1, 2], function ($sum, $x) { return $sum + A6::f($x); }, 0); line();
echo preg_replace_callback('/\d/', function ($m) { return A7::f($m[0]); }, 'a1b2'); line();
array_walk($list, function (&$x) { $x = A8::f($x); }); echo json_encode($list); line();
echo call_user_func_array(function ($x) { return A9::f($x); }, [5]); line();
echo json_encode(iterator_to_array((function () { yield A10::C; yield from (function () { yield 'k' => A11::C; })(); return A12::C; })())); line();
$generator = (function () { try { $x = yield 1; echo $x; yield A13::f($x); } finally { echo A14::C; } })();
echo $generator->current(), $generator->send(5); unset($generator); line();
$fiber = new Fiber(function () { $a = new SuspendOne; echo SuspendTwo::C; return 'done'; });
echo $fiber->start(), ' | ', $fiber->resume('r1'), ' | ', $fiber->resume('r2'); echo $fiber->getReturn(); line();
set_error_handler(function ($level, $message) { echo "[$message ", A15::C, '] '; return true; });
echo $undefined, A16::C; line();
restore_error_handler();
class Dies { function __destruct() { echo A17::C; } }
$dies = new Dies; $dies = null; line();
function scope() { $dies = new class { function __destruct() { echo A18::C; } }; return A19::C; }
echo scope(); line();
ob_start(function ($text) { return strtoupper($text); }); echo A20::C, 'buffered'; ob_end_flush(); line();
echo json_encode(new class implements JsonSerializable { function jsonSerialize(): mixed { return A21::C; } }); line();
foreach (new class implements IteratorAggregate { function getIterator(): Iterator { return new ArrayIterator([A22::C, A23::C]); } } as $v) echo $v; line();
echo (new ReflectionFunction(function ($x) { return A24::f($x); }))->invoke(3); line();
--EXPECT--
<A1 {closure:2}@10 {closure:10}@- array_map@10> [2,3]
<A2 {closure:2}@11 {closure:11}@- array_map@11> [2,3]
<A5 {closure:2}@12 {closure:12}@- usort@12> [1,2,3]
<A6 {closure:2}@13 {closure:13}@- array_reduce@13> 5
<A7 {closure:2}@14 {closure:14}@- preg_replace_callback@14> a2b3
<A8 {closure:2}@15 {closure:15}@- array_walk@15> [2,3,4]
<A9 {closure:2}@16 {closure:16}@16> 6
<A10 {closure:2}@17 {closure:17}@- iterator_to_array@17> <A11 {closure:2}@17 {closure:17}:17}@17 {closure:17}@- iterator_to_array@17> <A12 {closure:2}@17 {closure:17}@- iterator_to_array@17> {"0":1,"k":1}
15<A13 {closure:2}@18 {closure:18}@- send@19> 6<A14 {closure:2}@18 {closure:18}@19> 1
<SuspendOne {closure:2}@20 {closure:20}@- start@21> in SuspendOne | r1 <SuspendTwo {closure:2}@20 {closure:20}@- resume@21> in SuspendTwo | r2 1done
[Undefined variable $undefined <A15 {closure:2}@22 {closure:22}@23> 1] <A16 {closure:2}@23> 1
<A17 {closure:2}@25 __destruct@26> 1
<A19 {closure:2}@27 scope@28> <A18 {closure:2}@27 __destruct@28> 11
<A20 {CLOSURE:2}@29> 1BUFFERED
<A21 {closure:2}@30 jsonSerialize@- json_encode@30> 1
<A22 {closure:2}@31 getIterator@31> <A23 {closure:2}@31 getIterator@31> 11
<A24 {closure:2}@32 {closure:32}@- invoke@32> 4
