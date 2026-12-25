--TEST--
A function of the namespace is found before the arguments of the call run
--FILE--
<?php
namespace App;
function own($what) { if (!function_exists("App\\array_map")) eval("namespace App; $what"); return [1, 2]; }
// The function is found before its arguments run: the first call is still the built-in's.
function a() { return array_map(fn($x) => $x + 1, own('function array_map(...$a) { return "own map " . count($a); }')); }
echo json_encode(a()), "\n";
try { echo json_encode(a()), "\n"; } catch (\Error $e) { echo $e->getMessage(), "\n"; }
function b() { return array_map(fn($x) => $x + 1, [1]); }
echo json_encode(b()), json_encode(b()), "\n";
// Decided at the first run of a site
function c($n) { return array_filter([1, 2, 3], fn($x) => $x > $n); }
echo json_encode(c(1)), "\n";
eval('namespace App; function array_filter(&$a, $f = null) { $a = 9; return "own filter " . ($f ? $f(5) : "-"); }');
echo json_encode(c(1)), "\n";
function d($l) { try { $r = array_filter($l, fn($x) => $x > 2); } catch (\Error $e) { $r = $e->getMessage(); } return [$r, $l]; }
echo json_encode(d([1, 2, 3])), "\n";
echo json_encode(d([1, 2, 3])), "\n";
// By reference, a variable declared by the call
eval('namespace App; function array_reduce($f, &$out) { $out = $f(2, 3); return "own reduce"; }');
function e() { $r = array_reduce(fn($a, $b) => $a * $b, $made); return [$r, $made]; }
echo json_encode(e()), json_encode(e()), "\n";
function f() { $o = new \stdClass; $r = array_reduce(function ($a, $b) use ($o) { return $a . $b; }, $o->x['k']); return [$r, $o]; }
echo json_encode(f()), "\n";
// named and spread arguments to a namespaced function and to the built-in
eval('namespace App; function usort(array $x, callable $by) { return $by(...$x); }');
echo json_encode([usort(by: fn($a, $b) => $a - $b, x: [5, 3]), usort(...[[5, 3], fn($a, $b) => $a + $b])]), "\n";
echo json_encode([array_any(callback: fn($x) => $x == 2, array: [1, 2]), array_all(...[[1, 2], fn($x) => $x == 2])]), "\n";
// returns by reference
eval('namespace App; function &array_find($f, $a) { static $s = [1]; return $s; }');
function g() { $r = &array_find(fn($x) => 1, 2); $r[] = count($r); return $r; }
echo json_encode(g()), json_encode(g()), "\n";
// the namespaced function sees the closure's own static variables per creation
eval('namespace App; function call_it($f) { return [$f(), $f(), $f()]; }');
function h() { return call_it(function () { static $n = 0; return ++$n; }); }
echo json_encode([h(), h()]), "\n";
function i($l) { return array_map2(fn($x) => $x, $l); }
try { i([1]); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
[2,3]
[2,3]
"own map 2""own map 2"
{"1":2,"2":3}
{"1":2,"2":3}
["own filter 1",9]
["own filter 1",9]
["own reduce",6]["own reduce",6]
["own reduce",{"x":{"k":"23"}}]
[2,8]
[true,false]
[1,1][1,1,2]
[[1,2,3],[1,2,3]]
Call to undefined function App\array_map2()
