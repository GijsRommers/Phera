//! Regression tests for Tier-1 OOP paths, checked against PHP 8.5 (`php -n`):
//! - `$this->prop[$k]` reads through the property site cache
//! - built-ins called on a call's result (`strlen($c->resolve($id))`)
//! - `return` from inside `foreach` over arrays
//! - string-key array reads and string comparisons in the loop
//! - callees that leave the fast tier on every call
//! - `(bool)`, `(int)` and `(string)` casts of every kind of plain value
//! - returns of frames called with more arguments than they declare
//! - concatenation of strings and integers

use phera_runtime::Runtime;
use tempfile::tempdir;

/// Runs `code` as `test.php`; the script's path in messages reads `%TEST%`.
/// The directory is resolved first (on macOS the temporary directory is
/// behind a symbolic link), so the path matches the one in messages.
fn run(code: &str) -> String {
    let dir = tempdir().unwrap();
    let script = dir.path().canonicalize().unwrap().join("test.php");
    std::fs::write(&script, code).unwrap();
    let result = Runtime::new()
        .run_file_blocking(&script, &[], None)
        .expect("run");
    String::from_utf8(result.output)
        .unwrap()
        .replace(&script.display().to_string(), "%TEST%")
}

/// Loose and strict comparisons of two strings, in branches, `switch` and
/// values: `==` compares bytes unless both strings are numeric. The matrix
/// is checked as one MD5 (compare with `php -n` on a failure).
#[test]
fn string_comparisons_match_php() {
    let out = run(r###"<?php
// Loose and strict string comparisons, in branches, switches and values.
$xs = ['abc', 'ABC', '', '0', '00', ' 1', '1 ', '1', '01', '1e1', '10', '.5', '0.5', '-0', '+0', "\t1", "\n", '1a', 'null', str_repeat('x', 3) . 'y', 'xxxy', implode('', ['1', '0'])];
for ($round = 0; $round < 3; $round++) {
    $line = '';
    foreach ($xs as $a) {
        foreach ($xs as $b) {
            $v = ($a == $b ? 1 : 0) . ($a != $b ? 1 : 0) . ($a === $b ? 1 : 0) . ($a !== $b ? 1 : 0);
            if ($a == $b) { $v .= 'b'; }
            if ($a != $b) { $v .= 'n'; }
            if ($a === $b) { $v .= 'i'; }
            if ($a !== $b) { $v .= 'x'; }
            switch ($a) { case $b: $v .= 's'; break; default: $v .= 'd'; }
            $line .= $v . ' ';
        }
        $line .= "\n";
    }
    if ($round === 2) { echo md5($line), "\n"; }
}
function kind(string $method): string {
    switch ($method) {
        case 'GET': return 'read';
        case 'POST': return 'write';
        case '10': return 'ten';
        default: return 'other';
    }
}
foreach (['GET', 'POST', 'get', '1e1', '10', ' 10', '010', ''] as $m) { echo $m, '=', kind($m), "\n"; }
"###);
    assert_eq!(
        out,
        r###"1eea71e6f7b305e170c1046ac344301b
GET=read
POST=write
get=other
1e1=ten
10=ten
 10=ten
010=ten
=other
"###
    );
}

/// `$array['key']` in every fetch mode: a hit, a miss (warning or null),
/// a reference element, a numeric string key, destructuring, `ArrayAccess`
/// objects, string and null bases.
#[test]
fn string_key_reads_match_php() {
    let out = run(r###"<?php
// Reading array elements by a string literal key, in every fetch mode.
class Bag implements ArrayAccess {
    public function offsetExists(mixed $o): bool { echo "exists($o) "; return $o === 'method'; }
    public function offsetGet(mixed $o): mixed { echo "get($o) "; return strtoupper($o); }
    public function offsetSet(mixed $o, mixed $v): void {}
    public function offsetUnset(mixed $o): void {}
}
function route(array $routes, string $method, string $path): ?array {
    foreach ($routes as $route) {
        if ($route['method'] === $method && $route['path'] === $path) {
            return $route;
        }
    }
    return null;
}
$routes = [];
foreach (['GET', 'POST', 'PUT'] as $m) {
    foreach (['/a', '/b', '/c'] as $p) {
        $routes[] = ['method' => $m, 'path' => $p, 'name' => strtolower($m) . $p];
    }
}
$hits = 0;
for ($i = 0; $i < 300; $i++) {
    $r = route($routes, ['GET', 'POST', 'PUT', 'DELETE'][$i % 4], ['/a', '/b', '/c'][$i % 3]);
    $hits += $r === null ? 0 : strlen($r['name']);
}
echo $hits, "\n";
$shared = 'one';
$row = ['ref' => &$shared, '1' => 'int-key', 'null' => null, 'zero' => '0'];
for ($i = 0; $i < 3; $i++) {
    $shared = "v$i";
    var_dump($row['ref'], $row['1'], $row['missing'] ?? 'dflt', isset($row['null']), isset($row['zero']), empty($row['zero']), empty($row['nope']), $row['null'] ?? 'was-null');
}
$copy = $row['ref'];
$shared = 'changed';
var_dump($copy);
echo $row['missing'], "|\n";
[$a, $b] = ['x' => 1, 'y' => 2] + [0 => 'p', 1 => 'q'];
var_dump($a, $b);
$bag = new Bag();
for ($i = 0; $i < 2; $i++) {
    var_dump($bag['method'], $bag['path'] ?? 'none', isset($bag['method']), empty($bag['path']));
}
$s = 'abc';
var_dump($s['0'] ?? 'n', isset($s['x']));
$n = null;
var_dump($n['k'] ?? 'null-base');
echo $n['k'], "|\n";
"###);
    assert_eq!(
        out,
        r###"1200
string(2) "v0"
string(7) "int-key"
string(4) "dflt"
bool(false)
bool(true)
bool(true)
bool(true)
string(8) "was-null"
string(2) "v1"
string(7) "int-key"
string(4) "dflt"
bool(false)
bool(true)
bool(true)
bool(true)
string(8) "was-null"
string(2) "v2"
string(7) "int-key"
string(4) "dflt"
bool(false)
bool(true)
bool(true)
bool(true)
string(8) "was-null"
string(2) "v2"

Warning: Undefined array key "missing" in %TEST% on line 38
|
string(1) "p"
string(1) "q"
get(method) exists(path) exists(method) exists(path) string(6) "METHOD"
string(4) "none"
bool(true)
bool(true)
get(method) exists(path) exists(method) exists(path) string(6) "METHOD"
string(4) "none"
bool(true)
bool(true)
string(1) "a"
bool(false)
string(9) "null-base"

Warning: Trying to access array offset on null in %TEST% on line 49
|
"###
    );
}

/// A `return` from inside `foreach` loops over arrays keeps destructor
/// order; by-reference loops, iterators and generators still end as in PHP.
#[test]
fn return_inside_foreach_matches_php() {
    let out = run(r###"<?php
// A return from inside foreach loops over arrays, and over objects.
class Noisy {
    public function __construct(public string $name) {}
    public function __destruct() { echo "drop {$this->name}\n"; }
}
function first_named(array $items, string $name): ?Noisy {
    foreach ($items as $key => $item) {
        foreach ([1, 2] as $unused) {
            if ($item->name === $name) {
                return $item;
            }
        }
    }
    return null;
}
function make(): array { return [new Noisy('a'), new Noisy('b'), new Noisy('c')]; }
for ($i = 0; $i < 3; $i++) {
    echo "round $i\n";
    $found = first_named(make(), 'b');
    echo "found {$found->name}\n";
    $found = null;
    echo "after\n";
}
function by_ref(array &$items): int {
    foreach ($items as &$v) {
        if ($v > 2) { $v = 0; return 1; }
        $v++;
    }
    return 0;
}
$xs = [1, 2, 3, 4];
for ($i = 0; $i < 3; $i++) { echo by_ref($xs), json_encode($xs), "\n"; }
function from_iterator(Iterator $it): mixed {
    foreach ($it as $k => $v) { if ($v === 2) { return "$k:$v"; } }
    return null;
}
for ($i = 0; $i < 2; $i++) { echo from_iterator(new ArrayIterator([5, 2, 9])), "\n"; }
function gen() { try { yield 1; yield 2; yield 3; } finally { echo "gen closed\n"; } }
function from_generator(): int { foreach (gen() as $v) { if ($v === 2) { return $v; } } return 0; }
for ($i = 0; $i < 2; $i++) { echo from_generator(), "\n"; }
echo "end\n";
"###);
    assert_eq!(
        out,
        r###"round 0
drop a
drop c
found b
drop b
after
round 1
drop a
drop c
found b
drop b
after
round 2
drop a
drop c
found b
drop b
after
1[2,3,0,4]
1[3,0,0,4]
1[0,0,0,4]
1:2
1:2
gen closed
2
gen closed
2
end
"###
    );
}

/// Built-ins whose argument is a method's result, answered in the loop,
/// with coercions, deprecations and a `TypeError`.
#[test]
fn builtin_calls_of_call_results_match_php() {
    let out = run(r###"<?php
// Built-in calls whose argument is the result of a call, answered in the loop.
class Container {
    private array $entries = ['a' => 'alpha', 'n' => 42, 'f' => 1.5, 'x' => null, 'arr' => ['p', 'q']];
    public function resolve(string $id): mixed { return $this->entries[$id] ?? null; }
}
$c = new Container();
for ($round = 0; $round < 3; $round++) {
    $out = [];
    foreach (['a', 'n', 'f'] as $id) {
        $out[] = strlen($c->resolve($id));
        $out[] = str_starts_with($c->resolve($id), 'al') ? 'y' : 'n';
        $out[] = str_contains($c->resolve($id), '2') ? 'y' : 'n';
        $out[] = strtoupper($c->resolve($id));
        $out[] = trim($c->resolve($id), 'a');
        $out[] = substr($c->resolve($id), 1);
        $out[] = abs($c->resolve('n')) + ord($c->resolve($id));
    }
    $out[] = in_array('q', $c->resolve('arr'), true) ? 'in' : 'out';
    $out[] = implode('-', $c->resolve('arr'));
    $out[] = count(explode('l', $c->resolve('a')));
    if ($round === 2) { echo implode(',', $out), "\n"; }
}
try { echo strlen($c->resolve('arr')); } catch (TypeError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
echo strlen($c->resolve('x')), "\n";
"###);
    assert_eq!(
        out,
        r###"
Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17

Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17

Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17

Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17

Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17

Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17

Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17

Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17

Deprecated: ord(): Providing a string that is not one byte long is deprecated. Use ord($str[0]) instead in %TEST% on line 17
5,y,n,ALPHA,lph,lpha,139,2,n,y,42,42,2,94,3,n,n,1.5,1.5,.5,91,in,p-q,2
TypeError: strlen(): Argument #1 ($string) must be of type string, array given

Deprecated: strlen(): Passing null to parameter #1 ($string) of type string is deprecated in %TEST% on line 25
0
"###
    );
}

/// Strict types and a namespaced function of a built-in's name keep their
/// meaning for calls of call results.
#[test]
fn builtin_calls_in_namespace_and_strict_mode_match_php() {
    let out = run(r###"<?php
declare(strict_types=1);
namespace App;
function strlen(mixed $s): int { return 99; }
class Box { public function get(): mixed { return 12345; } }
$b = new Box();
for ($i = 0; $i < 3; $i++) {
    echo strlen($b->get()), ' ', \strtoupper((string) $b->get()), "\n";
    try { echo \str_starts_with($b->get(), '1') ? 'y' : 'n', "\n"; } catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
}
"###);
    assert_eq!(
        out,
        r###"99 12345
str_starts_with(): Argument #1 ($haystack) must be of type string, int given
99 12345
str_starts_with(): Argument #1 ($haystack) must be of type string, int given
99 12345
str_starts_with(): Argument #1 ($haystack) must be of type string, int given
"###
    );
}

/// `$this->prop[$k]` with `isset`, `??`, `empty` and a plain read, on
/// arrays, null, `ArrayAccess` objects and a magic `__get`.
#[test]
fn this_property_element_reads_match_php() {
    let out = run(r###"<?php
// `$this->prop[$k]` reads in every mode.
class Registry {
    private array $items = ['a' => 1, 'z' => 0, 'n' => null, 's' => 'str'];
    public ?array $maybe = null;
    public ArrayObject $bag;
    public function __construct() { $this->bag = new ArrayObject(['k' => 'v']); }
    public function has(string $k): bool { return isset($this->items[$k]); }
    public function get(string $k): mixed { return $this->items[$k] ?? 'default'; }
    public function blank(string $k): bool { return empty($this->items[$k]); }
    public function raw(string $k): mixed { return $this->items[$k]; }
    public function maybe(string $k): mixed { return $this->maybe[$k] ?? 'no-array'; }
    public function bag(string $k): mixed { return $this->bag[$k] ?? 'no-key'; }
    public function set(string $k, mixed $v): void { $this->items[$k] = $v; }
    public function drop(): void { unset($this->items); }
}
class Magic extends Registry {
    public function __get($name) { echo "__get($name) "; return ['a' => 'magic']; }
}
$r = new Registry();
for ($i = 0; $i < 3; $i++) {
    $out = [];
    foreach (['a', 'z', 'n', 's', 'missing'] as $k) {
        $out[] = var_export($r->has($k), true) . '/' . var_export($r->get($k), true) . '/' . var_export($r->blank($k), true);
    }
    $out[] = $r->maybe('x');
    $out[] = $r->bag('k') . $r->bag('q');
    echo implode(' ', $out), "\n";
}
$r->maybe = ['x' => 'set'];
echo $r->maybe('x'), "\n";
$ref = 'by-ref';
$r->set('r', 0);
echo var_export($r->raw('missing'), true), "\n";
$m = new Magic();
$m->drop();
for ($i = 0; $i < 2; $i++) { echo var_export($m->get('a'), true), ' ', var_export($m->has('a'), true), "\n"; }
"###);
    assert_eq!(
        out,
        r###"true/1/false true/0/true false/'default'/true true/'str'/false false/'default'/true no-array vno-key
true/1/false true/0/true false/'default'/true true/'str'/false false/'default'/true no-array vno-key
true/1/false true/0/true false/'default'/true true/'str'/false false/'default'/true no-array vno-key
set

Warning: Undefined array key "missing" in %TEST% on line 11
NULL
__get(items) 'magic' __get(items) true
__get(items) 'magic' __get(items) true
"###
    );
}

/// A callee that leaves the fast tier on every call, called from a hot loop.
#[test]
fn callees_leaving_the_fast_tier_match_php() {
    let out = run(r###"<?php
// A callee that leaves the fast tier on every call, called from a hot loop.
function dynamic(int $i): int {
    $name = 'v' . ($i % 3);
    $$name = $i;
    return ($v0 ?? 0) + ($v1 ?? 0) * 2 + ($v2 ?? 0) * 3;
}
function typed(mixed $x): int { return is_int($x) ? $x * 2 : (int) $x + 1; }
$sum = 0;
for ($i = 0; $i < 2000; $i++) {
    $sum += dynamic($i);
    $sum += typed($i % 5 === 0 ? (string) $i : $i);
}
echo $sum, "\n";
class Router {
    private array $routes = [];
    public function add(string $m, string $p): void { $this->routes[] = compact('m', 'p'); }
    public function match(string $m, string $p): int {
        foreach ($this->routes as $i => $r) { if ($r['m'] === $m && $r['p'] === $p) { return $i; } }
        return -1;
    }
}
$router = new Router();
foreach (['GET', 'POST'] as $m) { foreach (['/x', '/y', '/z'] as $p) { $router->add($m, $p); } }
$t = 0;
for ($i = 0; $i < 3000; $i++) { $t += $router->match($i % 2 ? 'GET' : 'POST', ['/x', '/y', '/z', '/w'][$i % 4]); }
echo $t, "\n";
"###);
    assert_eq!(
        out,
        r###"7596734
6000
"###
    );
}

/// Functions, methods and closures called with more arguments than they
/// declare (`array_filter` with `ARRAY_FILTER_USE_BOTH`, `array_map` over
/// two arrays, `array_reduce`, direct calls), entered from a native loop and
/// returning to it or to PHP code, with `func_get_args()` and traces that
/// show the surplus arguments, before and while objects with destructors
/// are alive.
#[test]
fn surplus_argument_returns_match_php() {
    let out = run(r###"<?php
// Closures and functions called with more arguments than they declare,
// returning to a native loop and to PHP code, with and without objects
// that have destructors alive (which changes how a return releases).
function one($a) { return $a * 2; }
function counted($a) { return func_num_args() . ':' . implode(',', func_get_args()); }
function looped($a) { $s = 0; foreach ([1, 2, 3] as $v) { if ($v === 2) { return $s + $a; } $s += $v; } return -1; }
$items = ['a' => 1, 'b' => 2, 'c' => 3, 'd' => 4];
for ($round = 0; $round < 3; $round++) {
    echo json_encode(array_filter($items, fn ($v) => $v % 2 === 0, ARRAY_FILTER_USE_BOTH)), "\n";
    echo json_encode(array_filter($items, function ($v) { return $v > 1; }, ARRAY_FILTER_USE_BOTH)), "\n";
    echo json_encode(array_map(fn ($x) => $x + 1, [1, 2, 3], [4, 5, 6])), "\n";
    echo json_encode(array_map('counted', [1, 2], [3, 4])), "\n";
    echo json_encode(array_filter($items, function ($v) { return func_num_args() === 2 && $v < 3; }, ARRAY_FILTER_USE_BOTH)), "\n";
    echo one(5, 6, 7), ' ', counted(1, 2, 3), ' ', looped(10, 20), "\n";
    $f = function ($x) use ($round) { foreach ([$x, $round] as $v) { if ($v > 100) { return 'big'; } } return $x + $round; };
    echo $f(1, 2), ' ', $f(200, 'extra'), ' ', implode(',', array_map($f, [1, 2], ['k', 'l'])), "\n";
    $list = [3, 1, 2]; usort($list, fn ($a) => $a <=> 0); echo implode(",", $list), "\n";
}
class Keeper {
    public function keep($v) { return func_num_args() === 2 && $v !== 2; }
    public static function args($v) { return implode('/', func_get_args()); }
}
function traced($v) {
    if ($v === 3) { echo (new Exception('t'))->getTraceAsString(), "\n"; }
    return $v > 1;
}
for ($round = 0; $round < 2; $round++) {
    echo json_encode(array_filter($items, [new Keeper, 'keep'], ARRAY_FILTER_USE_BOTH)), "\n";
    echo json_encode(array_map([Keeper::class, 'args'], [1, 2], ['x', 'y'])), "\n";
    echo json_encode(array_map('Keeper::args', [1, 2], ['x', 'y'])), "\n";
    echo json_encode(array_filter($items, function ($v) { return implode(',', func_get_args()) !== '2,b'; }, ARRAY_FILTER_USE_BOTH)), "\n";
    echo json_encode(array_map(fn () => func_num_args(), [1, 2], [3, 4])), "\n";
    echo json_encode(array_map(function () { return func_get_args(); }, [1, 2], [3, 4])), "\n";
    echo json_encode(array_filter(['a' => 1, 'b' => 3], 'traced', ARRAY_FILTER_USE_BOTH)), "\n";
    echo json_encode(array_filter(['a' => 1, 'b' => 3], function ($v) { if ($v === 3) { echo (new Exception('c'))->getTraceAsString(), "\n"; } return true; }, ARRAY_FILTER_USE_BOTH)), "\n";
    echo array_reduce([1, 2, 3], fn ($carry) => $carry + 1, 0), "\n";
}
class Noisy {
    public function __construct(public string $name) {}
    public function __destruct() { echo "destruct {$this->name}\n"; }
}
function keepFirst($a) { echo "in keepFirst {$a->name}\n"; return $a->name; }
$kept = new Noisy('kept'); echo keepFirst($kept, new Noisy('surplus')), "\n"; unset($kept);
$objects = [new Noisy('x'), new Noisy('y')];
echo json_encode(array_map(fn ($o) => $o->name, $objects, [new Noisy('m'), new Noisy('n')])), "\n";
echo json_encode(array_filter(['p' => 1, 'q' => 2], fn ($v) => $v === 2, ARRAY_FILTER_USE_BOTH)), "\n";
unset($objects);
echo "end\n";
"###);
    assert_eq!(
        out,
        r###"{"b":2,"d":4}
{"b":2,"c":3,"d":4}
[2,3,4]
["2:1,3","2:2,4"]
{"a":1,"b":2}
10 3:1,2,3 11
1 big 1,2
1,2,3
{"b":2,"d":4}
{"b":2,"c":3,"d":4}
[2,3,4]
["2:1,3","2:2,4"]
{"a":1,"b":2}
10 3:1,2,3 11
2 big 2,3
1,2,3
{"b":2,"d":4}
{"b":2,"c":3,"d":4}
[2,3,4]
["2:1,3","2:2,4"]
{"a":1,"b":2}
10 3:1,2,3 11
3 big 3,4
1,2,3
{"a":1,"c":3,"d":4}
["1\/x","2\/y"]
["1\/x","2\/y"]
{"a":1,"c":3,"d":4}
[2,2]
[[1,3],[2,4]]
#0 [internal function]: traced(3, 'b')
#1 %TEST%(35): array_filter(Array, 'traced', 1)
#2 {main}
{"b":3}
#0 [internal function]: {closure:%TEST%:36}(3, 'b')
#1 %TEST%(36): array_filter(Array, Object(Closure), 1)
#2 {main}
{"a":1,"b":3}
3
{"a":1,"c":3,"d":4}
["1\/x","2\/y"]
["1\/x","2\/y"]
{"a":1,"c":3,"d":4}
[2,2]
[[1,3],[2,4]]
#0 [internal function]: traced(3, 'b')
#1 %TEST%(35): array_filter(Array, 'traced', 1)
#2 {main}
{"b":3}
#0 [internal function]: {closure:%TEST%:36}(3, 'b')
#1 %TEST%(36): array_filter(Array, Object(Closure), 1)
#2 {main}
{"a":1,"b":3}
3
in keepFirst kept
destruct surplus
kept
destruct kept
destruct m
destruct n
["x","y"]
{"q":2}
destruct x
destruct y
end
"###
    );
}

/// `.` and `.=` on strings, integers (`PHP_INT_MIN` included) and the
/// operands that convert in the general handler (floats, booleans, null).
#[test]
fn concatenation_matches_php() {
    let out = run(r###"<?php
$values = [0, -1, 7, PHP_INT_MAX, PHP_INT_MIN, '', 'ab', '0', '-5', 1.5, true, null, 'x y'];
$out = [];
for ($round = 0; $round < 3; $round++) {
    foreach ($values as $a) {
        foreach ($values as $b) {
            $s = $a . $b;
            $t = $a;
            $t .= $b;
            $out[] = var_export($s, true) . '|' . var_export($t, true);
        }
    }
}
echo md5(implode("\n", $out)), "\n";
echo 1 . 2, ' ', -3 . 'x', ' ', 'y' . PHP_INT_MIN, ' ', '' . 5, ' ', 5 . '', "\n";
$i = 10; $s = 'n=' . $i . ',' . ($i * 2) . ';';
var_dump($s, 'a' . 'b' === 'ab', ('1' . '0') == '10', ('1' . 'e1') == '10');
"###);
    assert_eq!(
        out,
        r###"cd2082d20815d8ce7d78fde65d0b4fdc
12 -3x y-9223372036854775808 5 5
string(8) "n=10,20;"
bool(true)
bool(true)
bool(true)
"###
    );
}

/// `(bool)`, `(int)` and `(string)` of null, booleans, integers, floats
/// (NaN and infinities warn), numeric and other strings, and arrays.
#[test]
fn casts_match_php() {
    let out = run(r###"<?php
$values = [null, true, false, 0, 1, -7, 0.0, -0.0, 1.5, NAN, INF, -INF, 1e30, '', '0', '00', '0.0', ' 1', '1 ', '12abc', 'abc', '9223372036854775808', '-9223372036854775809', '1e3', '0x1A', "\n", [], [0], ['a' => 1]];
function casts(array $values): void {
for ($round = 0; $round < 3; $round++) {
    $out = [];
    foreach ($values as $i => $v) {
        $b = (bool) $v;
        $n = (int) $v;
        $s = is_array($v) ? 'array' : (string) $v;
        $out[] = $i . ':' . var_export($b, true) . ',' . var_export($n, true) . ',' . var_export($s, true);
    }
    echo implode("\n", $out), "\n";
}
}
casts($values);
function flags(array $o) { return [(bool) ($o['x'] ?? false), (int) ($o['n'] ?? '5'), (string) ($o['b'] ?? true)]; }
var_dump(flags([]), flags(['x' => 'yes', 'n' => '42abc', 'b' => null]));
"###);
    assert_eq!(
        out,
        r###"
Warning: unexpected NAN value was coerced to bool in %TEST% on line 7

Warning: The float NAN is not representable as an int, cast occurred in %TEST% on line 8

Warning: unexpected NAN value was coerced to string in %TEST% on line 9

Warning: The float INF is not representable as an int, cast occurred in %TEST% on line 8

Warning: The float -INF is not representable as an int, cast occurred in %TEST% on line 8

Warning: The float 1.0E+30 is not representable as an int, cast occurred in %TEST% on line 8
0:false,0,''
1:true,1,'1'
2:false,0,''
3:false,0,'0'
4:true,1,'1'
5:true,-7,'-7'
6:false,0,'0'
7:false,0,'-0'
8:true,1,'1.5'
9:true,0,'NAN'
10:true,0,'INF'
11:true,0,'-INF'
12:true,5076964154930102272,'1.0E+30'
13:false,0,''
14:false,0,'0'
15:true,0,'00'
16:true,0,'0.0'
17:true,1,' 1'
18:true,1,'1 '
19:true,12,'12abc'
20:true,0,'abc'
21:true,9223372036854775807,'9223372036854775808'
22:true,-9223372036854775807-1,'-9223372036854775809'
23:true,1000,'1e3'
24:true,0,'0x1A'
25:true,0,'
'
26:false,0,'array'
27:true,1,'array'
28:true,1,'array'

Warning: unexpected NAN value was coerced to bool in %TEST% on line 7

Warning: The float NAN is not representable as an int, cast occurred in %TEST% on line 8

Warning: unexpected NAN value was coerced to string in %TEST% on line 9

Warning: The float INF is not representable as an int, cast occurred in %TEST% on line 8

Warning: The float -INF is not representable as an int, cast occurred in %TEST% on line 8

Warning: The float 1.0E+30 is not representable as an int, cast occurred in %TEST% on line 8
0:false,0,''
1:true,1,'1'
2:false,0,''
3:false,0,'0'
4:true,1,'1'
5:true,-7,'-7'
6:false,0,'0'
7:false,0,'-0'
8:true,1,'1.5'
9:true,0,'NAN'
10:true,0,'INF'
11:true,0,'-INF'
12:true,5076964154930102272,'1.0E+30'
13:false,0,''
14:false,0,'0'
15:true,0,'00'
16:true,0,'0.0'
17:true,1,' 1'
18:true,1,'1 '
19:true,12,'12abc'
20:true,0,'abc'
21:true,9223372036854775807,'9223372036854775808'
22:true,-9223372036854775807-1,'-9223372036854775809'
23:true,1000,'1e3'
24:true,0,'0x1A'
25:true,0,'
'
26:false,0,'array'
27:true,1,'array'
28:true,1,'array'

Warning: unexpected NAN value was coerced to bool in %TEST% on line 7

Warning: The float NAN is not representable as an int, cast occurred in %TEST% on line 8

Warning: unexpected NAN value was coerced to string in %TEST% on line 9

Warning: The float INF is not representable as an int, cast occurred in %TEST% on line 8

Warning: The float -INF is not representable as an int, cast occurred in %TEST% on line 8

Warning: The float 1.0E+30 is not representable as an int, cast occurred in %TEST% on line 8
0:false,0,''
1:true,1,'1'
2:false,0,''
3:false,0,'0'
4:true,1,'1'
5:true,-7,'-7'
6:false,0,'0'
7:false,0,'-0'
8:true,1,'1.5'
9:true,0,'NAN'
10:true,0,'INF'
11:true,0,'-INF'
12:true,5076964154930102272,'1.0E+30'
13:false,0,''
14:false,0,'0'
15:true,0,'00'
16:true,0,'0.0'
17:true,1,' 1'
18:true,1,'1 '
19:true,12,'12abc'
20:true,0,'abc'
21:true,9223372036854775807,'9223372036854775808'
22:true,-9223372036854775807-1,'-9223372036854775809'
23:true,1000,'1e3'
24:true,0,'0x1A'
25:true,0,'
'
26:false,0,'array'
27:true,1,'array'
28:true,1,'array'
array(3) {
  [0]=>
  bool(false)
  [1]=>
  int(5)
  [2]=>
  string(1) "1"
}
array(3) {
  [0]=>
  bool(true)
  [1]=>
  int(42)
  [2]=>
  string(1) "1"
}
"###
    );
}
