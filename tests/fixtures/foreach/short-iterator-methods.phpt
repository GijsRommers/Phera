--TEST--
foreach over short iterator methods, and everything that can go wrong in them
--FILE--
<?php
namespace App;
// Short iterator methods, with everything that can go wrong in them.
set_error_handler(function ($n, $m, $f, $l) { echo "[$m @$l]\n"; return true; });
function show(string $title, \Traversable $it, int $most = 6): void {
    echo "== $title\n"; $n = 0;
    try { foreach ($it as $k => $v) { echo json_encode($k), ' => ', json_encode($v), "\n"; if (++$n >= $most) break; } }
    catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), ' ', $e->getTraceAsString(), "\n"; }
    $n = 0;
    try { foreach ($it as $v) { echo json_encode($v), "\n"; if (++$n >= $most) break; } }
    catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; }
}
class A implements \Iterator {
    public $p = 0; public array $items = [1, 'two', 3.5, null, [5]];
    public function current(): mixed { return $this->items[$this->p]; }
    public function key(): mixed { return $this->p; }
    public function next(): void { ++$this->p; }
    public function rewind(): void { $this->p = 0; }
    public function valid(): bool { return isset($this->items[$this->p]); }
}
class B extends A { public function valid(): bool { return $this->p < count($this->items); } }
class C extends A { public function valid(): bool { return $this->p <= \count($this->items); } }
class D extends A { public function valid(): bool { return \array_key_exists($this->p, $this->items); } public function next(): void { $this->p++; } }
class E extends A { private $keys = ['a', 'b', 'c']; private int $n = 0;
    public function current(): mixed { return $this->items[$this->keys[$this->n]] ?? 'none'; } public function key(): string { return $this->keys[$this->n]; }
    public function next(): void { $this->n++; } public function rewind(): void { $this->n = 0; } public function valid(): bool { return isset($this->keys[$this->n]) && $this->n >= 0; } }
show('list to null', new A); show('count', new B); show('one too many', new C); show('key exists', new D);
$e = new E; show('keys', $e); $e->items = ['b' => 'x', 'c' => null]; show('keys and values', $e);
$o = new B; $o->p = 'text'; $o->items = [1, 2]; show('restarts', $o);
$o = new B; $r = &$o->p; show('position is a reference', $o); $r = 1; unset($r); show('no longer', $o);
$o = new B; $r = &$o->items; show('items are a reference', $o); unset($r);
$o = new B; $r = 5; $o->items = [1, 2, 3]; $o->items[1] = &$r; show('an element is a reference', $o); $r = null; show('to null', $o); $o2 = new A; $o2->items = $o->items; show('isset of it', $o2);
$o = new B; unset($o->p); show('position is unset', $o);
$o = new B; unset($o->items); show('items are unset', $o);
class F extends A { public ?array $typed; public function current(): mixed { return $this->typed[$this->p]; } public function valid(): bool { return $this->p < 2; } }
show('uninitialized', new F); $f = new F; $f->typed = null; show('null array', $f); $f->typed = [1 => 'x']; show('missing element', $f);
class G extends A { public function rewind(): void { $this->p = PHP_INT_MAX - 1; } public function valid(): bool { return true; } public function current(): mixed { return $this->p; } }
show('overflow', new G, 4);
class H extends A { public int $q = PHP_INT_MAX; public function next(): void { $this->q++; } public function current(): mixed { return $this->q; } public function valid(): bool { return true; } }
show('typed overflow', new H, 4);
class I extends A { public $f = 1.5; public function current(): float { return $this->p; } public function key(): int { return $this->f; } public function valid(): bool { return $this->p < 2; } }
show('returns to convert', new I);
class J extends A { public $o; public function current(): \stdClass { return $this->o; } public function key(): ?self { return $this->p ? $this : null; } public function valid(): bool { return $this->p < 2; } }
$j = new J; $j->o = (object) ['a' => 1]; show('objects', $j); $j->o = new \ArrayObject; show('wrong object', $j);
class K extends A { public function valid(): bool { return key($this->items) !== null; } public function current(): mixed { return current($this->items); } public function key(): mixed { return key($this->items); }
    public function next(): void { next($this->items); } public function rewind(): void { reset($this->items); } }
show('array pointer', new K); $k = new K; $k->items = ['x' => [1], 'y' => false, 'z' => 0]; show('array pointer, keys', $k);
class L extends A { public readonly int $ro; public function __construct() { $this->ro = 1; } public function next(): void { $this->ro++; } public function valid(): bool { return true; } }
show('readonly', new L);
class M extends A { public int $h { get { echo "get\n"; return 7; } set { echo "set $value\n"; } } public function current(): mixed { return $this->h; } public function next(): void { ++$this->p; } public function valid(): bool { return $this->p < 2; } }
show('hook', new M);
class N extends A { public function __get($n) { echo "__get $n\n"; return 9; } public function current(): mixed { return $this->nope; } public function valid(): bool { return $this->p < 2; } }
show('magic', new N);
class O extends A { private $p2 = 0; public function next(): void { $this->p2++; } public function key(): mixed { return $this->p2; } public function valid(): bool { return $this->p2 < 3; } public function rewind(): void { $this->p2 = 0; } public function current(): mixed { return static::class; } }
class P extends O { public $p2 = 'mine'; } show('private of the parent', new P);
class Q extends A { public $a = 10; public $b = 3; public function current(): mixed { return $this->a % $this->b; } public function key(): mixed { return $this->a . '-' . $this->b; } public function next(): void { $this->b--; } public function valid(): bool { return $this->b >= 0; } }
show('modulo by zero', new Q);
class R extends A { public function valid(): bool { return $this->p != 2 ? true : false; } public function key(): mixed { return $this->p == 1 ? 'one' : ($this->p > 1 ? 'more' : null); } }
show('branches', new R);
class S extends A { public $s = 'text'; public function current(): mixed { return $this->s[$this->p]; } public function valid(): bool { return $this->p < 5; } }
show('string offsets', new S);
class T extends A { public function current(): mixed { return $this->items['0'] ; } public function key(): mixed { return $this->items[true]; } public function valid(): bool { return $this->p < 1; } }
show('odd keys', new T);
class U extends A { public $d = 0; public function next(): void { $this->p -= -1; } public function rewind(): void { $this->p = $this->d; } }
show('other writes', new U);
class V extends A { public function next(): void { ++$this->p; } public function valid(): bool { return !($this->p >= 3); } public function current(): mixed { return $this->items; } }
show('whole array', new V);
// A function of the namespace declared later than the first use.
$b = new B; foreach ($b as $v) { echo '.'; } echo "\n";
if (true) { function count($x) { echo "own count\n"; return 1; } }
class B2 extends A { public function valid(): bool { return $this->p < count($this->items); } }
show('own count', new B2); show('bound earlier', new B);
// Values survive what the loop does to the object.
$o = new B; $o->items = [[1], [2], [3]]; foreach ($o as $k => $v) { if (is_array($v)) $v[] = $k; echo json_encode([$v, $o->items]), "\n"; $o->items[] = 'more'; if ($k > 3) break; }
$o = new B; $o->items = [new \stdClass, new \stdClass]; foreach ($o as $v) { $v->x = 1; } echo json_encode($o->items), "\n";
abstract class W implements \Iterator { public function rewind(): void {} public function valid(): bool { return false; } public function next(): void {} public function key(): mixed { return 1; } public function current(): mixed { return 1; } }
show('anonymous', new class extends W { });
$lazy = (new \ReflectionClass(B::class))->newLazyGhost(function ($o) { echo "init\n"; }); show('lazy', $lazy);
class T1 extends A { public $by = 2; public function next(): void { $this->p += 2; } public function valid(): bool { return $this->p != 6; } } show('step of two', new T1);
class T2 extends A { public function rewind(): void { $this->p = 4; } public function next(): void { $this->p -= 1; } public function valid(): bool { return $this->p >= 0; } } show('backwards', new T2);
class T3 extends T1 { public function next(): void { $this->p += $this->by; } public function current(): mixed { return $this->p; } } $t = new T3; show('step from a property', $t);
foreach ([1.5, '3', null, [1], 'x', PHP_INT_MAX] as $by) { $t->by = $by; show('step by ' . json_encode($by), $t, 3); }
class T4 extends A { public $limit = 2; public function current(): mixed { return $this->p; } public function valid(): bool { return $this->p < $this->limit; } public function key(): int { return $this->p === $this->limit; } }
$t = new T4; show('key converts', $t); foreach ([2.5, '2', null, true, [], 'x'] as $limit) { $t->limit = $limit; show('limit ' . json_encode($limit), $t, 3); }
--EXPECTF--
== list to null
0 => 1
1 => "two"
2 => 3.5
1
"two"
3.5
== count
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
== one too many
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
[Undefined array key 5 @15]
5 => null
1
"two"
3.5
null
[5]
[Undefined array key 5 @15]
null
== key exists
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
== keys
"a" => "none"
"b" => "none"
"c" => "none"
"none"
"none"
"none"
== keys and values
"a" => "none"
"b" => "x"
"c" => "none"
"none"
"x"
"none"
== restarts
0 => 1
1 => 2
1
2
== position is a reference
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
== no longer
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
== items are a reference
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
== an element is a reference
0 => 1
1 => 5
2 => 3
1
5
3
== to null
0 => 1
1 => null
2 => 3
1
null
3
== isset of it
0 => 1
1
== position is unset
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
== items are unset
Error: Typed property App\A::$items must not be accessed before initialization @21 #0 %s(7): App\B->valid()
#1 %s(34): App\show('items are unset', Object(App\B))
#2 {main}
Error: Typed property App\A::$items must not be accessed before initialization @21
== uninitialized
Error: Typed property App\F::$typed must not be accessed before initialization @35 #0 %s(7): App\F->current()
#1 %s(36): App\show('uninitialized', Object(App\F))
#2 {main}
Error: Typed property App\F::$typed must not be accessed before initialization @35
== null array
[Trying to access array offset on null @35]
0 => null
[Trying to access array offset on null @35]
1 => null
[Trying to access array offset on null @35]
null
[Trying to access array offset on null @35]
null
== missing element
[Undefined array key 0 @35]
0 => null
1 => "x"
[Undefined array key 0 @35]
null
"x"
== overflow
9223372036854775806 => 9223372036854775806
9223372036854775807 => 9223372036854775807
9.223372036854776e+18 => 9.223372036854776e+18
9.223372036854776e+18 => 9.223372036854776e+18
9223372036854775806
9223372036854775807
9.223372036854776e+18
9.223372036854776e+18
== typed overflow
0 => 9223372036854775807
TypeError: Cannot increment property App\H::$q of type int past its maximal value @39 #0 %s(7): App\H->next()
#1 %s(40): App\show('typed overflow', Object(App\H), 4)
#2 {main}
9223372036854775807
TypeError: Cannot increment property App\H::$q of type int past its maximal value @39
== returns to convert
[Implicit conversion from float 1.5 to int loses precision @41]
1 => 0
[Implicit conversion from float 1.5 to int loses precision @41]
1 => 1
0
1
== objects
null => {"a":1}
{"p":1,"items":[1,"two",3.5,null,[5]],"o":{"a":1}} => {"a":1}
{"a":1}
{"a":1}
== wrong object
TypeError: App\J::current(): Return value must be of type stdClass, ArrayObject returned @43 #0 %s(7): App\J->current()
#1 %s(44): App\show('wrong object', Object(App\J))
#2 {main}
TypeError: App\J::current(): Return value must be of type stdClass, ArrayObject returned @43
== array pointer
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
== array pointer, keys
"x" => [1]
"y" => false
"z" => 0
[1]
false
0
== readonly
0 => 1
Error: Cannot modify readonly property App\L::$ro @48 #0 %s(7): App\L->next()
#1 %s(49): App\show('readonly', Object(App\L))
#2 {main}
1
Error: Cannot modify readonly property App\L::$ro @48
== hook
get
0 => 7
get
1 => 7
get
7
get
7
== magic
__get nope
0 => 9
__get nope
1 => 9
__get nope
9
__get nope
9
== private of the parent
0 => "App\\P"
1 => "App\\P"
2 => "App\\P"
"App\\P"
"App\\P"
"App\\P"
== modulo by zero
"10-3" => 1
"10-2" => 0
"10-1" => 0
DivisionByZeroError: Modulo by zero @56 #0 %s(7): App\Q->current()
#1 %s(57): App\show('modulo by zero', Object(App\Q))
#2 {main}
DivisionByZeroError: Modulo by zero @56
== branches
null => 1
"one" => "two"
1
"two"
== string offsets
0 => "t"
1 => "e"
2 => "x"
3 => "t"
[Uninitialized string offset 4 @60]
4 => ""
"t"
"e"
"x"
"t"
[Uninitialized string offset 4 @60]
""
== odd keys
"two" => 1
1
== other writes
0 => 1
1 => "two"
2 => 3.5
1
"two"
3.5
== whole array
0 => [1,"two",3.5,null,[5]]
1 => [1,"two",3.5,null,[5]]
2 => [1,"two",3.5,null,[5]]
[1,"two",3.5,null,[5]]
[1,"two",3.5,null,[5]]
[1,"two",3.5,null,[5]]
.....
== own count
own count
0 => 1
own count
own count
1
own count
== bound earlier
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
[[1,0],[[1],[2],[3]]]
[[2,1],[[1],[2],[3],"more"]]
[[3,2],[[1],[2],[3],"more","more"]]
["more",[[1],[2],[3],"more","more","more"]]
["more",[[1],[2],[3],"more","more","more","more"]]
[{"x":1},{"x":1}]
== anonymous
== lazy
init
0 => 1
1 => "two"
2 => 3.5
3 => null
4 => [5]
1
"two"
3.5
null
[5]
== step of two
0 => 1
2 => 3.5
4 => [5]
1
3.5
[5]
== backwards
4 => [5]
3 => null
2 => 3.5
1 => "two"
0 => 1
[5]
null
3.5
"two"
1
== step from a property
0 => 0
2 => 2
4 => 4
0
2
4
== step by 1.5
0 => 0
1.5 => 1.5
3 => 3
0
1.5
3
== step by "3"
0 => 0
3 => 3
0
3
== step by null
0 => 0
0 => 0
0 => 0
0
0
0
== step by [1]
0 => 0
TypeError: Unsupported operand types: int + array @81 #0 %s(7): App\T3->next()
#1 %s(82): App\show('step by [1]', Object(App\T3), 3)
#2 {main}
0
TypeError: Unsupported operand types: int + array @81
== step by "x"
0 => 0
TypeError: Unsupported operand types: int + string @81 #0 %s(7): App\T3->next()
#1 %s(82): App\show('step by "x"', Object(App\T3), 3)
#2 {main}
0
TypeError: Unsupported operand types: int + string @81
== step by 9223372036854775807
0 => 0
9223372036854775807 => 9223372036854775807
1.8446744073709552e+19 => 1.8446744073709552e+19
0
9223372036854775807
1.8446744073709552e+19
== key converts
0 => 0
0 => 1
0
1
== limit 2.5
0 => 0
0 => 1
0 => 2
0
1
2
== limit "2"
0 => 0
0 => 1
0
1
== limit null
== limit true
0 => 0
0
== limit []
0 => 0
0 => 1
0 => 2
0
1
2
== limit "x"
0 => 0
0 => 1
0 => 2
0
1
2
