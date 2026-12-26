--TEST--
Callables given as values, surplus arguments and class queries in hot loops
--FILE--
<?php
// Each part runs often enough to stay in the interpreter's own loop; what
// goes wrong in a call must look the same there.
class Noisy {
    public function __construct(private string $name) {}
    public function __destruct() { echo "[{$this->name}]"; }
}
class Shop {
    public int $calls = 0;
    public function price(int $item, float $rate = 2.0): float { $this->calls++; return $item * $rate; }
    private function secret(int $x): int { return $x + 1; }
    protected function family(int $x): int { return $x + 2; }
    public static function make(int $x): string { return static::class . $x; }
    public function own(int $x): int { return call_user_func([$this, 'secret'], $x) + call_user_func([$this, 'family'], $x); }
    public function all(): array { return func_get_args(); }
    public function trace(): string { return (new Exception)->getTraceAsString(); }
}
class Branch extends Shop {
    public function price(int $item, float $rate = 3.0): float { return -parent::price($item, $rate); }
    private function secret(int $x): int { return 1000; }
}
class Magic {
    public function __call(string $name, array $arguments): string { return $name . '/' . implode(',', $arguments); }
    public static function __callStatic(string $name, array $arguments): string { return "static $name/" . count($arguments); }
    public function __invoke(int $x): int { return $x * 7; }
}
class Hidden { private function no() { return 1; } }
abstract class Base { abstract public function open(); public static function shut() { return static::class; } }

function twice(int $x): int { return $x * 2; }
function all() { return func_get_args(); }
function count_all($a = null) { return func_num_args(); }
function rest($a, $b = 5) { return [$a, $b, func_num_args(), func_get_args()]; }
function change(&$x) { $x++; return $x; }
function ignores($a) { $a = 9; return func_get_args(); }
function trace_of($a) { return (new Exception)->getTraceAsString(); }
function thrower($a) { throw new LogicException("no $a"); }

set_error_handler(function (int $level, string $message) { echo "<$message>\n"; return true; });

function show(string $what, mixed $value): void { echo $what, ': ', json_encode($value), "\n"; }

function by_name(array $callables, array $values): void {
    foreach ($callables as $what => $callable) {
        $results = [];
        for ($round = 0; $round < 3; ++$round) {
            foreach ($values as $value) {
                try {
                    $results[] = call_user_func($callable, $value);
                    $results[] = $callable($value);
                    $results[] = call_user_func_array($callable, [$value]);
                } catch (Throwable $e) {
                    $results[] = get_class($e) . ': ' . $e->getMessage();
                }
            }
        }
        show($what, array_values(array_unique($results, SORT_REGULAR)));
    }
}

$shop = new Shop;
by_name([
    'function' => 'twice',
    'other case' => 'TWICE',
    'global name' => '\twice',
    'built-in' => 'strrev',
    'native type error' => 'array_sum',
    'intrinsic' => 'get_debug_type',
    'closure' => fn (int $x) => $x + 0.5,
    'static closure' => static function ($x) { return [$x]; },
    'method' => [$shop, 'price'],
    'method in capitals' => [$shop, 'PRICE'],
    'child' => [new Branch, 'price'],
    'parent' => [new Branch, 'parent::price'],
    'static on an object' => [new Branch, 'make'],
    'static' => ['Branch', 'make'],
    'static in one name' => 'Branch::make',
    'instance method of a class' => ['Shop', 'price'],
    'private' => [$shop, 'secret'],
    'protected' => [$shop, 'family'],
    'inside' => [$shop, 'own'],
    'inside a child' => [new Branch, 'own'],
    'magic' => [new Magic, 'anything'],
    'static magic' => ['Magic', 'anything'],
    'invokable' => new Magic,
    'hidden' => [new Hidden, 'no'],
    'abstract' => ['Base', 'open'],
    'static of an abstract class' => ['Base', 'shut'],
    'missing' => 'nothing_here',
    'missing class' => ['Nothing', 'here'],
    'one element' => [$shop],
    'number' => 5,
    'reference' => 'change',
    'reads the frame' => 'func_get_args',
], [3, 4]);
show('calls', $shop->calls);

function surplus(int $rounds): void {
    $shop = new Shop;
    $name = 'rest';
    for ($i = 0; $i < $rounds; ++$i) {
        $x = $i;
        $lines = [
            all(), all($i), all($i, 'b', [$i]), count_all($i, 2, 3), rest($i), rest($i, 6), rest($i, 6, 7, $x),
            ignores($i, $i + 1), $shop->all($i, $x), $name(1, 2, $i), call_user_func('rest', 1, 2, 3),
            call_user_func_array('rest', [1, 2, 3, 4]), call_user_func_array('rest', ['b' => 1, 'a' => 2]),
            all(...[1, 2], ...[3]), all(all($i, 1), twice($i)), Shop::make($i, 2, 3), (fn ($a) => func_get_args())(1, $i),
        ];
    }
    show('surplus', $lines);
    for ($i = 0; $i < 3; ++$i) {
        $line = trace_of($i, 'extra', [1]) . "\n" . $shop->trace(1, $i) . "\n" . call_user_func('trace_of', $i, 5);
    }
    echo preg_replace(['~/.*/~', '~\.php~'], '', $line), "\n";
}
surplus(5);

function released(int $rounds): void {
    for ($i = 0; $i < $rounds; ++$i) {
        count_all(new Noisy('a'), new Noisy('b'), new Noisy('c'));
        echo '-';
        call_user_func('count_all', new Noisy('d'), new Noisy('e'));
        echo '-';
        $all = all(new Noisy('f'), new Noisy('g'));
        echo '=';
        $all = null;
        echo method_exists(new Noisy('h'), '__destruct') ? 'yes' : 'no', get_class(new Noisy('i')), "\n";
    }
}
released(3);

function references(): void {
    for ($i = 0; $i < 3; ++$i) {
        $x = $i;
        $y = &$x;
        $f = 'twice';
        $g = &$f;
        $c = fn ($v) => $v;
        $d = &$c;
        $list = [$y, &$x];
        echo call_user_func($f, $y), call_user_func($d, $x), $g($x), call_user_func_array('rest', $list)[1],
            call_user_func('change', $x), $x, call_user_func_array('change', $list), $x, "\n";
    }
}
references();

function failing(): void {
    foreach (['thrower', 'twice', 'price'] as $name) {
        for ($i = 0; $i < 2; ++$i) {
            try {
                $name === 'price' ? call_user_func([new Shop, $name], 'x', 1.5) : call_user_func($name, "a$i", 2);
            } catch (Throwable $e) {
                echo get_class($e), ': ', preg_replace('~, called in .*~', '', $e->getMessage()), "\n",
                    preg_replace(['~/.*/~', '~\.php~'], '', $e->getTraceAsString()), "\n";
            }
        }
    }
}
failing();

function queries(array $things): void {
    foreach ($things as $thing) {
        for ($i = 0; $i < 3; ++$i) {
            $name = 'PRICE';
            $line = [
                method_exists($thing, $name), method_exists($thing, 'nope'), method_exists($thing, 'secret'),
                is_a($thing, 'Shop'), is_a($thing, 'shop', true), is_subclass_of($thing, Shop::class),
                is_object($thing) ? get_class($thing) : null, get_parent_class($thing), property_exists($thing, 'calls'),
                class_exists('Shop'), class_exists('Nope', false), \count(class_parents($thing)),
            ];
        }
        echo json_encode($line), "\n";
    }
    foreach ([[5, 'x'], [new Shop, 5], [new Shop, []]] as [$target, $name]) {
        try {
            var_dump(method_exists($target, $name));
        } catch (TypeError $e) {
            echo $e->getMessage(), "\n";
        }
    }
}
queries([new Shop, new Branch, 'Shop', 'Branch']);

// The callee is found before the arguments run.
function order(): void {
    for ($i = 0; $i < 3; ++$i) {
        $f = 'twice';
        echo call_user_func($f, ($f = 'strrev') ? 21 : 0), ' ', $f(($f = 'nope') ? 'ab' : ''), "\n";
    }
}
order();

class Built {
    public array $given;
    public function __construct($first) { $this->given = func_get_args(); }
    public function lazily($a) { yield $a; yield from func_get_args(); }
    public function bound(): Closure { return function ($a) { return [$this->given[0], $a, ...func_get_args()]; }; }
}
function walks($a) { foreach ([1, 2] as $x) { if ($x === 2) { return func_get_args(); } } }
function deep($n) { return $n === 0 ? func_get_args() : deep($n - 1, $n, [$n]); }
function catches($a) { try { throw new Exception('x'); } catch (Exception $e) { return func_get_arg(2) . $a; } }

function kinds(): void {
    for ($i = 0; $i < 3; ++$i) {
        $built = new Built($i, 'two', [$i]);
        $made = $built->bound();
        $line = [
            $built->given, iterator_to_array($built->lazily($i, 8, 9), false), $made($i, 'z'), call_user_func($made, $i, 'y'),
            walks($i, new ArrayObject([$i])), deep(3, 'x'), catches($i, 1, 'found '), array_map('walks', [1, 2], [3, 4]),
        ];
    }
    echo json_encode($line), "\n";
}
kinds();
--EXPECT--
function: [6,8]
other case: [6,8]
global name: [6,8]
built-in: ["3","4"]
native type error: ["TypeError: array_sum(): Argument #1 ($array) must be of type array, int given"]
intrinsic: ["int"]
closure: [3.5,4.5]
static closure: [[3],[4]]
method: [6,8]
method in capitals: [6,8]
child: [-9,-12]
<Callables of the form ["Branch", "parent::price"] are deprecated>
<Callables of the form ["Branch", "parent::price"] are deprecated>
<Callables of the form ["Branch", "parent::price"] are deprecated>
<Callables of the form ["Branch", "parent::price"] are deprecated>
<Callables of the form ["Branch", "parent::price"] are deprecated>
<Callables of the form ["Branch", "parent::price"] are deprecated>
parent: [6,"Error: Call to undefined method Branch::parent::price()",8]
static on an object: ["Branch3","Branch4"]
static: ["Branch3","Branch4"]
static in one name: ["Branch3","Branch4"]
instance method of a class: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, non-static method Shop::price() cannot be called statically"]
private: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method Shop::secret()"]
protected: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access protected method Shop::family()"]
inside: [9,11]
inside a child: [9,11]
magic: ["anything\/3","anything\/4"]
static magic: ["static anything\/1"]
invokable: [21,28]
hidden: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method Hidden::no()"]
abstract: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot call abstract method Base::open()"]
static of an abstract class: ["Base"]
missing: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, function \"nothing_here\" not found or invalid function name"]
missing class: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, class \"Nothing\" not found"]
one element: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, array callback must have exactly two members"]
number: ["TypeError: call_user_func(): Argument #1 ($callback) must be a valid callback, no array or string given"]
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
<change(): Argument #1 ($x) must be passed by reference, value given>
reference: [4,5,6]
reads the frame: ["ArgumentCountError: func_get_args() expects exactly 0 arguments, 1 given"]
calls: 36
surplus: [[],[4],[4,"b",[4]],3,[4,5,1,[4]],[4,6,2,[4,6]],[4,6,4,[4,6,7,4]],[9,5],[4,4],[1,2,3,[1,2,4]],[1,2,3,[1,2,3]],[1,2,4,[1,2,3,4]],[2,1,2,[2,1]],[1,2,3],[[4,1],8],"Shop4",[1,4]]
#0 callables-in-loops(112): trace_of(2, 'extra', Array)
#1 callables-in-loops(116): surplus(5)
#2 {main}
#0 callables-in-loops(112): Shop->trace(1, 2)
#1 callables-in-loops(116): surplus(5)
#2 {main}
#0 callables-in-loops(112): trace_of(2, 5)
#1 callables-in-loops(116): surplus(5)
#2 {main}
[a][b][c]-[d][e]-=[f][g][h]yes[i]Noisy
[a][b][c]-[d][e]-=[f][g][h]yes[i]Noisy
[a][b][c]-[d][e]-=[f][g][h]yes[i]Noisy
0000<change(): Argument #1 ($x) must be passed by reference, value given>
10<change(): Argument #1 ($x) must be passed by reference, value given>
10
2121<change(): Argument #1 ($x) must be passed by reference, value given>
21<change(): Argument #1 ($x) must be passed by reference, value given>
21
4242<change(): Argument #1 ($x) must be passed by reference, value given>
32<change(): Argument #1 ($x) must be passed by reference, value given>
32
LogicException: no a0
#0 callables-in-loops(151): thrower('a0', 2)
#1 callables-in-loops(159): failing()
#2 {main}
LogicException: no a1
#0 callables-in-loops(151): thrower('a1', 2)
#1 callables-in-loops(159): failing()
#2 {main}
TypeError: twice(): Argument #1 ($x) must be of type int, string given
#0 callables-in-loops(151): twice('a0', 2)
#1 callables-in-loops(159): failing()
#2 {main}
TypeError: twice(): Argument #1 ($x) must be of type int, string given
#0 callables-in-loops(151): twice('a1', 2)
#1 callables-in-loops(159): failing()
#2 {main}
TypeError: Shop::price(): Argument #1 ($item) must be of type int, string given
#0 callables-in-loops(151): Shop->price('x', 1.5)
#1 callables-in-loops(159): failing()
#2 {main}
TypeError: Shop::price(): Argument #1 ($item) must be of type int, string given
#0 callables-in-loops(151): Shop->price('x', 1.5)
#1 callables-in-loops(159): failing()
#2 {main}
[true,false,true,true,true,false,"Shop",false,true,true,false,0]
[true,false,true,true,true,true,"Branch","Shop",true,true,false,1]
[true,false,true,false,true,false,null,false,true,true,false,0]
[true,false,true,false,true,true,null,"Shop",true,true,false,1]
method_exists(): Argument #1 ($object_or_class) must be of type object|string, int given
bool(false)
method_exists(): Argument #2 ($method) must be of type string, array given
42 ba
42 ba
42 ba
[[2,"two",[2]],[2,2,8,9],[2,2,2,"z"],[2,2,2,"y"],[2,{"0":2}],[0,1,[1]],"found 2",[[1,3],[2,4]]]
