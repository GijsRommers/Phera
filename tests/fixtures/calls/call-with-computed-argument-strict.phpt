--TEST--
A call whose argument is computed first, with strict types
--FILE--
<?php declare(strict_types=1);
// Calls whose last argument is computed by the loop, then sent and called.
class D { public function __construct(public string $n) {} public function __destruct() { echo "~{$this->n} "; } }
interface HasId { public function id(int $x): int; }
class A implements HasId {
    public int $n = 3; public array $list = [1, 'k' => 2, 'n' => null]; public ?A $next = null;
    public function id(int $x): int { return $x; }
    public function any($x) { return $x; }
    public function str(string $s): string { return "<$s>"; }
    public function flt(float $f) { return $f; }
    public function nul(?int $x) { return $x; }
    public function uni(int|string $x) { return $x; }
    public function obj(A $a): string { return get_class($a); }
    public function self(self $a): string { return static::class . get_class($a); }
    public function ref(&$x) { $x .= '!'; return $x; }
    public function ref2($a, &$x) { $x = [$a, $x]; return $x; }
    public function def($x, $y = 5, ...$r) { return [$x, $y, $r]; }
    public function two($x, $y) { return [$x, $y]; }
    public function opt($x, int $y = 7) { return [$x, $y, func_num_args(), func_get_args()]; }
    public function boom($x) { throw new RuntimeException("boom " . json_encode($x)); }
    public function trace($x) { return array_map(fn($f) => ($f['class'] ?? '') . ($f['type'] ?? '') . preg_replace('~\{closure.*~', '{closure}', $f['function']) . json_encode($f['args'] ?? null) . ':' . ($f['line'] ?? '-'), debug_backtrace()); }
    public function gen($x) { yield $x; yield $x + 1; }
    public function never($x): never { throw new LogicException('never'); }
    public function void($x): void { echo "void:", json_encode($x), ' '; }
    public function it(iterable $x) { $o = []; foreach ($x as $k => $v) $o[] = "$k=$v"; return $o; }
    public function call(callable $c) { return $c(4); }
    public function keep($x) { static $all = []; $all[] = $x; return count($all); }
    public function change($x) { $x[] = 9; return $x; }
    public function __get($n) { echo "get:$n "; return $n; }
    public static function st(int $x): int { return $x * 2; }
    public static function late($x) { return static::class . $x; }
    protected function prot($x) { return "prot$x"; }
    private function priv($x) { return "priv$x"; }
    public function inner() { return [$this->prot($this->n + 1), $this->priv(self::st($this->n)), self::late($this->n), static::late($this->id($this->n))]; }
    public function fib($n) { return $n < 2 ? $n : $this->fib($n - 1) + $this->fib($n - 2); }
    public function __call($n, $a) { return "$n(" . json_encode($a) . ")"; }
    public static function __callStatic($n, $a) { return "::$n(" . json_encode($a) . ")"; }
}
class B extends A { public function id(int|string $x): int { return parent::id($x + 1) * 10; } private function priv($x) { return "B$x"; } }
class C2 { public $v; public function __construct($v) { $this->v = $v; echo "new:", json_encode($v), ' '; } }
class T3 { public function __construct(public readonly int $v = 1) {} public function with(int $v): static { return new static($v + $this->v); } }
function f_int(int $x) { return $x; }
function f_any($x) { return $x; }
function f_ref(&$x) { $x++; return $x; }
function f_two($a, $b) { return "$a|$b"; }
function mk($n) { return new D($n); }
function say($x) { echo "[$x]"; return $x; }
set_error_handler(function ($no, $m, $f, $l) { echo "{E$no:$m@$l} "; return true; });
$a = new A; $b = new B; $a->next = $b; $i = 4; $s = 'x'; $u = null; $arr = [3, 4, 'q' => ['z' => 8]];
$cases = [
 'path' => fn() => $a->id($a->n), 'add' => fn() => $a->id($i + 1), 'index' => fn() => $a->any($arr['q']['z']),
 'missing index' => fn() => $a->any($arr['none']), 'missing to int' => fn() => $a->id($arr['none']),
 'null to ?int' => fn() => $a->nul($a->list['n']), 'numeric string' => fn() => $a->id($i . ''), 'bad string' => fn() => $a->id($s . 'y'),
 'float exact' => fn() => $a->id($i / 2), 'float frac' => fn() => $a->id($i / 8), 'int to float' => fn() => $a->flt($i + 1),
 'int to string' => fn() => $a->str($i + 1), 'bool to int' => fn() => $a->id($i > 1), 'uni float' => fn() => $a->uni($i / 8),
 'array to int' => fn() => $a->id([$i]), 'obj ok' => fn() => $a->obj($a->next), 'obj sub' => fn() => $b->self($a->next), 'obj bad' => fn() => $a->obj(new T3($i)),
 'obj null' => fn() => $a->obj($b->next), 'ref prop' => function () use ($a) { $a->list['r'] = 'v'; return [$a->ref($a->list['r']), $a->list['r']]; },
 'ref expr' => fn() => $a->ref(say('t')), 'ref2' => function () use ($a, $arr) { $a->ref2($arr[0] + 1, $arr['new']); return $arr; },
 'def' => fn() => $a->def($i * 2), 'def2' => fn() => $a->def($i, $i * 2), 'def3' => fn() => $a->def($i, 2, $i * 2),
 'opt1' => fn() => $a->opt($i - 1), 'opt2' => fn() => $a->opt($i, $i - 1), 'opt3' => fn() => $a->opt($i, 1, $i - 1),
 'few' => fn() => $a->two($i - 1), 'none' => fn() => $a->two(), 'boom' => fn() => $a->boom($i - 1), 'throw in arg' => fn() => $a->any($a->boom($i)),
 'throw in 2nd' => fn() => $a->two(mk('p'), $a->boom($i)), 'trace' => fn() => $a->trace($i + 1), 'trace nested' => fn() => $a->any($a->trace($a->id($i + 1))),
 'gen' => fn() => iterator_to_array($a->gen($i + 1)), 'never' => fn() => $a->never($i + 1), 'void' => fn() => $a->void($i + 1),
 'iter' => fn() => $a->it([$i, $i + 1]), 'iter bad' => fn() => $a->it($i + 1), 'callable' => fn() => $a->call(fn($x) => $x * $i), 'callable bad' => fn() => $a->call($s . 'none'),
 'keep' => fn() => $a->keep([$i]) + $a->keep([$i + 1]), 'change' => fn() => [$a->change($a->list), count($a->list)],
 'magic get' => fn() => $a->any($a->nope), 'static' => fn() => A::st($i + 1), 'static late' => fn() => B::late($i + 1), 'static bad' => fn() => A::st([$i + 1]),
 'inner' => fn() => [$a->inner(), $b->inner()], 'parent' => fn() => $b->id($i + 1), 'parent str' => fn() => $b->id($i . '1'), 'fib' => fn() => $a->fib($i + 6),
 '__call' => fn() => $a->zip($i + 1), '__callStatic' => fn() => A::zap($i + 1), 'nested' => fn() => $a->id($a->id($a->id($i + 1) + 1) + 1),
 'dest temp' => function () use ($a) { $a->any(mk('t1')); echo 'after '; return $a->keep(1) > 0; }, 'dest recv' => function () { $o = new T3(2); return $o->with($o->v + 1)->with(4)->v; },
 'dest ignored' => function () use ($a) { $x = $a->any(mk('t2')); echo 'held '; $x = null; echo 'gone '; }, 'dest arg twice' => fn() => count($a->two(mk('l'), mk('r'))),
 'dest throw' => fn() => $a->boom([mk('q')]), 'recv replaced' => function () use ($a, $b) { $o = $a; return $o->two(get_class($o), get_class($o = $b)); },
 'recv nulled' => function () { $o = new A; $w = WeakReference::create($o); $r = $o->any([$o = null, 5][1]); return [$r, $w->get() === null]; },
 'local changed' => function () use ($a) { $x = 1; return $a->two($x, $x = 7); }, 'inc' => function () use ($a) { $x = 1; return [$a->two($x++, ++$x), $x]; },
 'ref local' => function () use ($a) { $x = 1; $y = &$x; return $a->two($y, $y += 4); }, 'new' => fn() => (new C2($i + 1))->v, 'new nested' => fn() => (new C2(new C2($i - 1)))->v->v,
 'new promoted' => fn() => (new T3($i + 1))->v, 'new bad' => fn() => new T3($s . 's'), 'f int' => fn() => f_int($i + 1), 'f bad' => fn() => f_int($s . 's'),
 'f ref' => function () { $q = [1]; return [f_ref($q[0]), $q]; }, 'f ref temp' => fn() => f_ref(say(3)), 'f two' => fn() => f_two(say(1), say(2)),
 'dyn' => function () use ($a, $i) { $m = 'id'; return $a->$m($i + 1); }, 'dynf' => function () use ($i) { $f = 'f_int'; return $f($i + 1); },
 'closure' => function () use ($i) { $c = fn(int $x) => $x + 1; return $c($i * 2); }, 'fcc' => fn() => $a->id(...)($i + 1),
 'undefined' => fn() => $a->any($zz), 'undefined add' => fn() => $a->any($zz + 1), 'nullsafe' => fn() => $b->next?->id(say(1)), 'null call' => fn() => $b->next->id(say(1)),
 'protected' => fn() => $a->prot($i + 1), 'ternary' => fn() => $a->any($i > 3 ? $a->n : $s), 'coalesce' => fn() => $a->any($arr['none'] ?? $i), 'match' => fn() => $a->str(match (true) { $i > 9 => 'big', default => 'small' }),
 'cast' => fn() => $a->str((string) $i), 'const' => fn() => $a->any(PHP_INT_SIZE), 'overflow' => fn() => $a->id(PHP_INT_MAX + $i), 'div zero' => fn() => $a->id($i % 0), 'array lit' => fn() => $a->any(['a' => $i, ...[1, 2]]),
 'spread' => fn() => $a->two(...[$i, $i + 1]), 'named' => fn() => $a->two(y: $i + 1, x: $i - 1), 'yield' => function () use ($a) { $g = (function () use ($a) { $r = $a->two(1, yield 'w'); echo json_encode($r); })(); $g->current(); $g->send('sent'); return $g->valid(); },
 'fiber' => function () use ($a) { $f = new Fiber(fn() => $a->two('f', $a->any(Fiber::suspend('s')))); $x = $f->start(); $f->resume('r'); return [$x, $f->getReturn()]; },
];
for ($round = 0; $round < 2; $round++) foreach ($cases as $name => $case) {
    echo "$name: ";
    try { echo json_encode($case()), "\n"; } catch (Throwable $e) {
        echo get_class($e), ' ', preg_replace('~ (called|passed)? ?in /\S+~', '', $e->getMessage()), ' @', $e->getLine(), ' ', count($e->getTrace()), "\n"; unset($e);
    }
}
function deep(int $n) { return $n === 0 ? count(debug_backtrace()) : deep($n - 1); }
echo deep(300 + $i), "\n";
echo "end\n";
--EXPECT--
path: 3
add: 5
index: 8
missing index: {E2:Undefined array key "none"@52} null
missing to int: {E2:Undefined array key "none"@52} TypeError A::id(): Argument #1 ($x) must be of type int, null given, on line 52 @7 2
null to ?int: null
numeric string: TypeError A::id(): Argument #1 ($x) must be of type int, string given, on line 53 @7 2
bad string: TypeError A::id(): Argument #1 ($x) must be of type int, string given, on line 53 @7 2
float exact: 2
float frac: TypeError A::id(): Argument #1 ($x) must be of type int, float given, on line 54 @7 2
int to float: 5
int to string: TypeError A::str(): Argument #1 ($s) must be of type string, int given, on line 55 @9 2
bool to int: TypeError A::id(): Argument #1 ($x) must be of type int, true given, on line 55 @7 2
uni float: TypeError A::uni(): Argument #1 ($x) must be of type string|int, float given, on line 55 @12 2
array to int: TypeError A::id(): Argument #1 ($x) must be of type int, array given, on line 56 @7 2
obj ok: "B"
obj sub: "BB"
obj bad: TypeError A::obj(): Argument #1 ($a) must be of type A, T3 given, on line 56 @13 2
obj null: TypeError A::obj(): Argument #1 ($a) must be of type A, null given, on line 57 @13 2
ref prop: ["v!","v!"]
ref expr: [t]{E8:Only variables should be passed by reference@58} "t!"
ref2: {"0":3,"1":4,"q":{"z":8},"new":[4,null]}
def: [8,5,[]]
def2: [4,8,[]]
def3: [4,2,[8]]
opt1: [3,7,1,[3]]
opt2: [4,3,2,[4,3]]
opt3: [4,1,3,[4,1,3]]
few: ArgumentCountError Too few arguments to function A::two(), 1 on line 61 and exactly 2 expected @18 2
none: ArgumentCountError Too few arguments to function A::two(), 0 on line 61 and exactly 2 expected @18 2
boom: RuntimeException boom 3 @20 2
throw in arg: RuntimeException boom 4 @20 2
throw in 2nd: ~p RuntimeException boom 4 @20 2
trace: ["A->trace[5]:62","{closure}[]:87"]
trace nested: ["A->trace[5]:62","{closure}[]:87"]
gen: [5,6]
never: LogicException never @23 2
void: void:5 null
iter: ["0=4","1=5"]
iter bad: TypeError A::it(): Argument #1 ($x) must be of type Traversable|array, int given, on line 64 @25 2
callable: 16
callable bad: TypeError A::call(): Argument #1 ($c) must be of type callable, string given, on line 64 @26 2
keep: 3
change: [{"0":1,"k":2,"n":null,"r":"v!","1":9},4]
magic get: get:nope "nope"
static: 10
static late: "B5"
static bad: TypeError A::st(): Argument #1 ($x) must be of type int, array given, on line 66 @30 2
inner: [["prot4","priv6","A3","A3"],["prot4","priv6","B3","B40"]]
parent: 60
parent str: 420
fib: 55
__call: "zip([5])"
__callStatic: "::zap([5])"
nested: 7
dest temp: ~t1 after true
dest recv: 9
dest ignored: held ~t2 gone null
dest arg twice: ~l ~r 2
dest throw: RuntimeException boom [{"n":"q"}] @20 2
~q recv replaced: ["A","B"]
recv nulled: [5,true]
local changed: [1,7]
inc: [[1,3],3]
ref local: [1,5]
new: new:5 5
new nested: new:3 new:{"v":3} 3
new promoted: 5
new bad: TypeError T3::__construct(): Argument #1 ($v) must be of type int, string given, on line 75 @41 2
f int: 5
f bad: TypeError f_int(): Argument #1 ($x) must be of type int, string given, on line 75 @42 2
f ref: [2,[2]]
f ref temp: [3]{E8:Only variables should be passed by reference@76} 4
f two: [1][2]"1|2"
dyn: 5
dynf: 5
closure: 9
fcc: 5
undefined: {E2:Undefined variable $zz@79} null
undefined add: {E2:Undefined variable $zz@79} 1
nullsafe: null
null call: Error Call to a member function id() on null @79 1
protected: "prot([5])"
ternary: 3
coalesce: 4
match: "<small>"
cast: "<4>"
const: 8
overflow: TypeError A::id(): Argument #1 ($x) must be of type int, float given, on line 81 @7 2
div zero: DivisionByZeroError Modulo by zero @81 1
array lit: {"a":4,"0":1,"1":2}
spread: [4,5]
named: [3,5]
yield: [1,"sent"]false
fiber: ["s",["f","r"]]
path: 3
add: 5
index: 8
missing index: {E2:Undefined array key "none"@52} null
missing to int: {E2:Undefined array key "none"@52} TypeError A::id(): Argument #1 ($x) must be of type int, null given, on line 52 @7 2
null to ?int: null
numeric string: TypeError A::id(): Argument #1 ($x) must be of type int, string given, on line 53 @7 2
bad string: TypeError A::id(): Argument #1 ($x) must be of type int, string given, on line 53 @7 2
float exact: 2
float frac: TypeError A::id(): Argument #1 ($x) must be of type int, float given, on line 54 @7 2
int to float: 5
int to string: TypeError A::str(): Argument #1 ($s) must be of type string, int given, on line 55 @9 2
bool to int: TypeError A::id(): Argument #1 ($x) must be of type int, true given, on line 55 @7 2
uni float: TypeError A::uni(): Argument #1 ($x) must be of type string|int, float given, on line 55 @12 2
array to int: TypeError A::id(): Argument #1 ($x) must be of type int, array given, on line 56 @7 2
obj ok: "B"
obj sub: "BB"
obj bad: TypeError A::obj(): Argument #1 ($a) must be of type A, T3 given, on line 56 @13 2
obj null: TypeError A::obj(): Argument #1 ($a) must be of type A, null given, on line 57 @13 2
ref prop: ["v!","v!"]
ref expr: [t]{E8:Only variables should be passed by reference@58} "t!"
ref2: {"0":3,"1":4,"q":{"z":8},"new":[4,null]}
def: [8,5,[]]
def2: [4,8,[]]
def3: [4,2,[8]]
opt1: [3,7,1,[3]]
opt2: [4,3,2,[4,3]]
opt3: [4,1,3,[4,1,3]]
few: ArgumentCountError Too few arguments to function A::two(), 1 on line 61 and exactly 2 expected @18 2
none: ArgumentCountError Too few arguments to function A::two(), 0 on line 61 and exactly 2 expected @18 2
boom: RuntimeException boom 3 @20 2
throw in arg: RuntimeException boom 4 @20 2
throw in 2nd: ~p RuntimeException boom 4 @20 2
trace: ["A->trace[5]:62","{closure}[]:87"]
trace nested: ["A->trace[5]:62","{closure}[]:87"]
gen: [5,6]
never: LogicException never @23 2
void: void:5 null
iter: ["0=4","1=5"]
iter bad: TypeError A::it(): Argument #1 ($x) must be of type Traversable|array, int given, on line 64 @25 2
callable: 16
callable bad: TypeError A::call(): Argument #1 ($c) must be of type callable, string given, on line 64 @26 2
keep: 9
change: [{"0":1,"k":2,"n":null,"r":"v!","1":9},4]
magic get: get:nope "nope"
static: 10
static late: "B5"
static bad: TypeError A::st(): Argument #1 ($x) must be of type int, array given, on line 66 @30 2
inner: [["prot4","priv6","A3","A3"],["prot4","priv6","B3","B40"]]
parent: 60
parent str: 420
fib: 55
__call: "zip([5])"
__callStatic: "::zap([5])"
nested: 7
dest temp: ~t1 after true
dest recv: 9
dest ignored: held ~t2 gone null
dest arg twice: ~l ~r 2
dest throw: RuntimeException boom [{"n":"q"}] @20 2
~q recv replaced: ["A","B"]
recv nulled: [5,true]
local changed: [1,7]
inc: [[1,3],3]
ref local: [1,5]
new: new:5 5
new nested: new:3 new:{"v":3} 3
new promoted: 5
new bad: TypeError T3::__construct(): Argument #1 ($v) must be of type int, string given, on line 75 @41 2
f int: 5
f bad: TypeError f_int(): Argument #1 ($x) must be of type int, string given, on line 75 @42 2
f ref: [2,[2]]
f ref temp: [3]{E8:Only variables should be passed by reference@76} 4
f two: [1][2]"1|2"
dyn: 5
dynf: 5
closure: 9
fcc: 5
undefined: {E2:Undefined variable $zz@79} null
undefined add: {E2:Undefined variable $zz@79} 1
nullsafe: null
null call: Error Call to a member function id() on null @79 1
protected: "prot([5])"
ternary: 3
coalesce: 4
match: "<small>"
cast: "<4>"
const: 8
overflow: TypeError A::id(): Argument #1 ($x) must be of type int, float given, on line 81 @7 2
div zero: DivisionByZeroError Modulo by zero @81 1
array lit: {"a":4,"0":1,"1":2}
spread: [4,5]
named: [3,5]
yield: [1,"sent"]false
fiber: ["s",["f","r"]]
305
end
