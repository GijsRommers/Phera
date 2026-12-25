--TEST--
Built-ins called without a backslash in a namespace take closures as in PHP
--FILE--
<?php
namespace App\Work;
function show($l, $v) { echo $l, ': ', is_string($v) ? $v : json_encode($v), "\n"; }
function name($f) { return (new \ReflectionFunction($f))->getName(); }
$list = [3, 1, 2]; $k = 10;
show('map', array_map(fn($x) => $x + $k, $list));
show('map fn', array_map(function ($x) use ($k) { return $x * $k; }, $list));
show('filter', array_filter($list, fn($x) => $x > 1));
show('filter both', array_filter(['a' => 1, 'b' => 2], fn($v, $key) => $key === 'b' && $v == 2, ARRAY_FILTER_USE_BOTH));
show('reduce', array_reduce($list, fn($c, $x) => $c + $x, 100));
show('reduce none', array_reduce($list, fn($c, $x) => $c . $x));
show('reduce empty', array_reduce([], fn($c, $x) => 1, 'init'));
show('find', array_find($list, fn($x) => $x < 3));
show('find key', array_find_key($list, fn($x) => $x < 3));
show('any', array_any($list, fn($x) => $x == 2));
show('all', array_all($list, fn($x, $k) => $k < 2));
usort($list, fn($a, $b) => $a <=> $b); show('usort', $list);
uksort($list, fn($a, $b) => $b <=> $a); show('uksort', $list);
array_walk($list, function (&$v, $key, $p) { $v = "$p$key$v"; }, 'p'); show('walk', $list);
show('nested', array_map(fn($r) => array_map(fn($x) => array_sum(array_filter([$x, $k], fn($y) => $y > 1)), $r), [[1, 2], [3]]));
show('deep', array_sum(array_map(fn($x) => $x + 1, array_filter(array_map(fn($x) => $x * 2, [1, 2, 3]), fn($x) => $x > 2))));
show('fcc', array_map(strtoupper(...), ['a', 'b']));
show('fcc trim', array_map(trim(...), [' a ', 'b ']));
class T { public $n = 5; static function s($x) { return static::class . $x; } function m($x) { return $x + $this->n; }
  function all($l) { return [array_map($this->m(...), $l), array_map(self::s(...), $l), array_map(static::s(...), $l), array_map([$this, 'm'], $l), array_map(fn($x) => $this->n * $x, $l), array_map(static fn($x) => isset($this) ? 1 : 0, $l)]; } }
class U extends T {}
show('methods', (new U)->all([1, 2]));
show('new', array_map([new T, 'm'], [1]));
function names() { return array_map(fn($f) => name($f), [fn() => 1, function () { return 2; }, static fn() => 3]); }
show('names', names());
show('is_callable', is_callable(fn() => 1));
show('gettype', gettype(function () {}));
show('count', count(array_map(fn($x) => $x, [1, 2])));
show('is_object', is_object(fn() => 1));
show('iter', iterator_to_array((function () { yield from array_map(fn($x) => $x, [1, 2]); })()));
show('gen', array_map(function ($x) { yield $x; }, [1])[0]->current());
show('ref capture', (function () { $n = 0; array_map(function ($x) use (&$n) { $n += $x; }, [1, 2, 3]); return $n; })());
show('call_user_func', call_user_func(fn($x) => $x + 1, 2));
show('cufa', call_user_func_array(fn(...$x) => count($x), [1, 2]));
show('compact', array_map(function ($x) { $y = 2; return compact('x', 'y'); }, [1]));
show('func_get_args', array_map(function () { return func_get_args(); }, [1, 2], [3, 4]));
show('string', "x" . implode(',', array_map(fn($x) => "<$x>", [1, 2])) . "y");
--EXPECT--
map: [13,11,12]
map fn: [30,10,20]
filter: {"0":3,"2":2}
filter both: {"b":2}
reduce: 106
reduce none: 312
reduce empty: init
find: 1
find key: 1
any: true
all: false
usort: [1,2,3]
uksort: {"2":3,"1":2,"0":1}
walk: {"2":"p23","1":"p12","0":"p01"}
nested: [[10,12],[13]]
deep: 12
fcc: ["A","B"]
fcc trim: ["a","b"]
methods: [[6,7],["App\\Work\\U1","App\\Work\\U2"],["App\\Work\\U1","App\\Work\\U2"],[6,7],[5,10],[0,0]]
new: [6]
names: ["{closure:App\\Work\\names():29}","{closure:App\\Work\\names():29}","{closure:App\\Work\\names():29}"]
is_callable: true
gettype: object
count: 2
is_object: true
iter: [1,2]
gen: 1
ref capture: 6
call_user_func: 3
cufa: 2
compact: [{"x":1,"y":2}]
func_get_args: [[1,3],[2,4]]
string: x<1>,<2>y
