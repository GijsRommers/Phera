--TEST--
unused-results-of-every-call
--FILE--
<?php
// Calls used as statements while an object with a destructor lives. What the
// function gives up goes in PHP's order: an unused temporary result, the
// variables (a returned one in its place), then `$this` and the closure.
class D {
    public static array $weak = [];
    function __construct(public string $n, public mixed $held = null) {}
    function __destruct() {
        $seen = '';
        foreach (self::$weak as $name => $weak) {
            $seen .= " $name:" . ($weak->get() ? 'lives' : 'gone');
        }
        echo "  ~$this->n$seen\n";
    }
}
class Fluent {
    private array $items = [];
    function __construct(public ?D $own = null) {}
    function add($x) { $this->items[] = $x; return $this; }
    function typed($x): static { $this->items = [$x]; return $this; }
    function named(D $x): Fluent { $local = $x; return $this; }
    function either($x): self|array|null { return $x ? $this : [$this]; }
    function local(): D { $first = new D('first'); $result = new D('result'); $last = new D('last'); return $result; }
    function temporary(): D { $first = new D('first'); return new D('temporary', $first); }
    function shared(): object { $a = new D('shared'); $b = $a; $c = new D('after'); return $a; }
    function items(): array { $x = new D('x'); return [new D('in list'), $x]; }
    function many(D ...$all): array { $local = new D('local'); return $all; }
    function manyTemporary(...$all): D { $local = new D('local'); return new D('made'); }
    static function make(string $n): static { $s = new static(new D($n)); return $s; }
    static function direct(string $n): static { return new static(new D($n)); }
    function __call($name, $arguments) { $local = new D("in $name"); return $arguments[0] ?? $this; }
    static function __callStatic($name, $arguments) { $local = new D("static $name"); return new D('from static'); }
    function __get($name) { $local = new D("get $name"); return new D("value $name"); }
    function __invoke($x) { $local = new D('invoked'); return $x; }
    function loop(array $list) { foreach ($list as $item) { $kept = $item; return $item; } }
    function &byReference() { $x = new D('by reference'); return $x; }
    function number() { $x = new D('beside a number'); return 7; }
    function text(): string { $x = new D('beside a text'); return str_repeat('ab', 3); }
    function nothing(): void { $x = new D('void'); }
    function recurse(int $n) { $x = new D("level $n"); if ($n) { $this->recurse($n - 1); } return $x; }
}
function f($p) { $x = new D('local'); return new D('result'); }
function same($p) { return $p; }
function weak(string $what) {
    $result = new D('watched');
    D::$weak = ['result' => WeakReference::create($result)];
    $other = new D('other');
    if ($what === 'local') { return $result; }
    $list = [$result]; $result = null;
    return $list[0];
}
function throwing() {
    $x = new class { function __destruct() { echo "  local\n"; throw new Exception('from the local'); } };
    return new class { function __destruct() { echo "  result\n"; throw new Exception('from the result'); } };
}
function shared_variable() { $a = new D('through a reference'); $same = &$a; $b = new D('after'); return $a; }
function &static_variable() { static $kept; $kept = new D('static'); $b = new D('beside it'); return $kept; }
function by_reference(&$x, ...$more) { $local = new D('local'); $x = new D('written'); return $x; }
function missing() { $local = new D('local'); return $nothing; }
function wrong(): D { $local = new D('local'); return [new D('refused')]; }
function converted(): string { $local = new D('local'); return 12; }
function nullable(?D $d = null): ?D { $local = new D('local'); return $d; }
function arguments() { $local = new D('local'); return func_get_args(); }
function overwritten($x) { $x = new D('instead'); return new D('result'); }
function run(string $title, callable $do) { echo "$title\n"; $do(); echo "  .\n"; }

$guard = new D('guard');
$fluent = new Fluent;
$cases = [
    'add' => function () use ($fluent) { $fluent->add(1); $fluent->add([2])->add(3); },
    'typed' => function () use ($fluent) { $fluent->typed(new D('replaced')); $fluent->typed(1); },
    'named' => function () use ($fluent) { $fluent->named(new D('argument')); },
    'either' => function () use ($fluent) { $fluent->either(1); $fluent->either(0); },
    'new' => function () { (new Fluent(new D('own')))->add(new D('item')); (new Fluent(new D('own 2')))->typed(1); },
    'local' => function () use ($fluent) { $fluent->local(); },
    'temporary' => function () use ($fluent) { $fluent->temporary(); },
    'shared' => function () use ($fluent) { $fluent->shared(); },
    'items' => function () use ($fluent) { $fluent->items(); },
    'many' => function () use ($fluent) { $fluent->many(new D('a'), new D('b')); $fluent->manyTemporary(new D('c'), new D('d')); $fluent->many(...['x' => new D('named')]); },
    'static' => function () { Fluent::make('made'); Fluent::direct('direct'); },
    'magic' => function () use ($fluent) { $fluent->unknown(new D('passed')); $fluent->unknown(); Fluent::unknownStatic(new D('passed')); $fluent->missing; },
    'invoke' => function () use ($fluent) { $fluent(new D('given')); (new Fluent(new D('callee')))(new D('given')); },
    'closures' => function () {
        (function () { $x = new D('local'); return new D('result'); })();
        $captured = new D('captured');
        (function () use ($captured) { return $captured; })();
        (fn() => new D('arrow'))();
        (static fn(D $d): D => $d)(new D('argument'));
        $first = same(...); $first(new D('callable'));
        unset($captured);
    },
    'loop' => function () use ($fluent) { $fluent->loop([new D('one'), new D('two')]); },
    'reference' => function () use ($fluent) { $fluent->byReference(); },
    'plain' => function () use ($fluent) { $fluent->number(); $fluent->text(); $fluent->nothing(); },
    'recurse' => function () use ($fluent) { $fluent->recurse(2); },
    'function' => function () { f(new D('argument')); same(new D('same')); },
    'conditional' => function () { true && same(new D('and')); false ?: same(new D('or')); [same(new D('listed'))]; },
    'used' => function () { $x = same(new D('kept')); echo "  kept\n"; $x = same(new D('next')); echo "  next\n"; },
    'weak' => function () { weak('local'); weak('list'); D::$weak = []; },
    'throwing' => function () {
        try { throwing(); echo "  not reached\n"; } catch (Exception $e) { echo '  caught ', $e->getMessage(), ' after ', $e->getPrevious()?->getMessage() ?? 'nothing', ' line ', $e->getLine(), "\n"; }
    },
    'variables' => function () {
        shared_variable(); static_variable(); echo "  again\n"; static_variable();
        $x = 1; by_reference($x); echo "  still there\n"; by_reference($x, new D('more')); unset($x);
        @missing(); converted(); nullable(); nullable(new D('argument'));
        arguments(new D('one'), new D('two')); overwritten(new D('first')); overwritten(new D('first'), new D('extra'));
    },
    'refused' => function () { try { wrong(); } catch (TypeError $e) { echo '  ', $e->getMessage(), "\n"; unset($e); } echo "  after\n"; },
    'call_user_func' => function () { call_user_func('f', new D('argument')); array_map(fn($x) => new D("mapped $x"), [1, 2]); usort($GLOBALS['two'], fn($a, $b) => [new D('compared'), 0][1]); },
];
$two = [1, 2];
foreach ($cases as $title => $do) { run($title, $do); }

// The same where the loops are hot.
final class Counted { public static int $gone = 0; public static string $order = ''; function __construct(public string $n) {} function __destruct() { self::$gone++; if (strlen(self::$order) < 60) { self::$order .= $this->n; } } }
final class Builder {
    private array $parts = [];
    private ?Counted $last = null;
    function with(int $i): static { $this->parts[$i & 7] = $i; return $this; }
    function hold(Counted $c): self { $old = $this->last; $this->last = $c; return $this; }
    function fresh(): Counted { $x = new Counted('x'); return new Counted('r'); }
    function own(): Counted { $a = new Counted('a'); $r = new Counted('b'); $c = new Counted('c'); return $r; }
    function sum(): int { return array_sum($this->parts); }
}
function hot(int $n): int {
    $builder = new Builder;
    for ($i = 0; $i < $n; $i++) {
        $builder->with($i);
        $builder->with($i + 1)->with($i + 2);
        if ($i % 50 === 0) { $builder->hold(new Counted('h')); $builder->fresh(); $builder->own(); }
    }
    return $builder->sum();
}
foreach ([10, 5000, 200000] as $n) {
    Counted::$gone = 0; Counted::$order = '';
    echo hot($n), ' ', Counted::$gone, ' ', Counted::$order, "\n";
}
echo "end\n";
--EXPECT--
add
  .
typed
  ~replaced
  .
named
  ~argument
  .
either
  .
new
  ~item
  ~own
  ~own 2
  .
local
  ~first
  ~result
  ~last
  .
temporary
  ~temporary
  ~first
  .
shared
  ~shared
  ~after
  .
items
  ~in list
  ~x
  .
many
  ~local
  ~a
  ~b
  ~made
  ~local
  ~c
  ~d
  ~local
  ~named
  .
static
  ~made
  ~direct
  .
magic
  ~passed
  ~in unknown
  ~in unknown
  ~from static
  ~passed
  ~static unknownStatic
  ~get missing
  ~value missing
  .
invoke
  ~given
  ~invoked
  ~given
  ~invoked
  ~callee
  .
closures
  ~result
  ~local
  ~arrow
  ~argument
  ~callable
  ~captured
  .
loop
  ~two
  ~one
  .
reference
  ~by reference
  .
plain
  ~beside a number
  ~beside a text
  ~void
  .
recurse
  ~level 0
  ~level 1
  ~level 2
  .
function
  ~result
  ~argument
  ~local
  ~same
  .
conditional
  ~and
  ~or
  ~listed
  .
used
  kept
  ~kept
  next
  ~next
  .
weak
  ~watched result:lives
  ~other result:gone
  ~other result:lives
  ~watched result:lives
  .
throwing
  result
  local
  caught from the local after from the result line 53
  .
variables
  ~through a reference
  ~after
  ~beside it
  again
  ~static
  ~beside it
  ~local
  still there
  ~written
  ~local
  ~more
  ~written
  ~local
  ~local
  ~local
  ~argument
  ~local
  ~local
  ~one
  ~two
  ~first
  ~result
  ~instead
  ~first
  ~result
  ~instead
  ~extra
  .
refused
  ~refused
  ~local
  wrong(): Return value must be of type D, array returned
  after
  .
call_user_func
  ~result
  ~argument
  ~local
  ~mapped 1
  ~mapped 2
  ~compared
  .
60 6 rxabch
39980 600 rxabchrxabchrxabchrxabchrxabchrxabchrxabchrxabchrxabchrxabch
1599980 24000 rxabchrxabchrxabchrxabchrxabchrxabchrxabchrxabchrxabchrxabch
end
  ~guard
  ~static
