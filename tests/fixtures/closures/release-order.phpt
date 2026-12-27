--TEST--
A closure frees what it holds in order: captures, static variables, $this
--FILE--
<?php
class Named {
    public $held;
    function __construct(public string $name, ...$held) { $this->held = $held; }
    function __destruct() { echo $this->name, ' '; }
}
// Without a destructor: its id shows when it was freed.
class Plain {
    public $first; private $second; protected $third = [1, [2]];
    function __construct(...$held) { [$this->first, $this->second] = $held + [null, null]; }
    function reader() { return fn() => $this->second; }
    function method() { return $this->method(...); }
    function with(...$more) { return function () use ($more) { return [$this, $more]; }; }
    function counted($value) {
        $counted = function ($new = null) { static $kept; if ($new) $kept = $new; return $this; };
        $counted($value);
        return $counted;
    }
}
function freed($what, $make) {
    echo str_pad($what, 12);
    $closure = $make();
    unset($make);
    echo 'made ';
    $closure = null;
    // New objects take the ids that came free, the last one first.
    $new = [];
    for ($i = 0; $i < 7; $i++) $new[] = new stdClass;
    echo '| ', implode(' ', array_map('spl_object_id', $new)), "\n";
}
$shared = new Named('shared');

freed('receiver', fn() => (new Plain(new Named('a'), new Named('b')))->reader());
freed('no owners', fn() => (new Plain(1, 'text'))->reader());
freed('method', fn() => (new Plain(new Named('a'), [new Named('b')]))->method());
freed('captures', fn() => (new Plain(new Named('this')))->with(new Named('a'), new Named('b')));
freed('static', fn() => (new Plain(new Named('this')))->counted(new Named('kept')));
freed('dynamic', function () {
    $plain = new Plain(new Named('declared'));
    @$plain->extra = new Named('extra');
    return $plain->reader();
});
freed('destructor', fn() => (function () { return $this; })->bindTo(new Named('outer', new Named('inner'), new Plain(new Named('last')))));
freed('shared', function () use ($shared) {
    $one = new Named('one', $shared);
    return function () use ($one, $shared) {};
});
freed('last owner', function () {
    $both = new Named('both');
    $first = new Named('first', $both);
    $list = [$both, new Named('second')];
    return function () use ($first, $list) {};
});
freed('reference', function () {
    $value = [new Named('a'), new Plain(new Named('b'))];
    $value[] = &$value[0];
    return function () use (&$value) {};
});
freed('array object', function () {
    $list = new ArrayObject([new Named('a'), (new Plain(new Named('b')))->reader()]);
    @$list->extra = new Named('extra');
    return function () use ($list) {};
});
freed('nested', function () {
    $inner = (new Plain(new Named('a'), new Named('b')))->with(new Named('c'));
    $outer = (new Plain($inner, new Named('d')))->with([new Named('e'), $inner]);
    unset($inner);
    return fn() => $outer;
});
freed('lazy', function () {
    $lazy = (new ReflectionClass('Plain'))->newLazyGhost(function ($object) { echo 'initialized '; });
    $held = new Named('held');
    return function () use ($lazy, $held) {};
});

function chain($depth, $every) {
    $closure = fn() => 'end';
    for ($i = 1; $i <= $depth; $i++) {
        $named = $i % $every ? null : new Named("$i");
        $previous = $closure;
        $closure = match ($i % 4) {
            0 => fn() => [$previous, $named],
            1 => (new Plain($previous, $named))->reader(),
            2 => (new Plain($named))->with([$previous]),
            3 => function () use (&$previous, $named) {},
        };
        unset($previous);
    }
    return $closure;
}
foreach ([10, 31, 32, 33, 34, 70, 200] as $depth) freed("chain $depth", fn() => chain($depth, 5));
freed('chain 1000', fn() => chain(1000, 300));

// A destructor that keeps what is being freed, and one that throws.
class Keeper { public $closure; function __destruct() { $GLOBALS['kept'] = $this; echo 'keeper '; } }
$keeper = new Keeper;
$keeper->closure = (new Plain(new Named('inside')))->reader();
$holder = function () use ($keeper) {};
unset($keeper);
$holder = null;
echo get_debug_type(($kept->closure)()), "\n";
$kept = null;
echo "\n";
class Thrower { function __destruct() { echo 'throws '; throw new Exception('from a destructor'); } }
$holder = (new Plain(new Thrower, new Named('next')))->with(new Named('capture'));
try { $holder = null; } catch (Exception $e) { echo $e->getMessage(), "\n"; }
unset($e);
echo "end\n";
--EXPECT--
receiver    made a b | 6 3 5 4 2 7 8
no owners   made | 2 7 8 4 5 3 6
method      made a b | 8 3 4 5 6 7 2
captures    made a b this | 3 7 6 4 5 2 8
static      made kept this | 6 2 5 4 8 7 3
dynamic     made extra declared | 5 7 8 4 3 2 6
destructor  made outer inner last | 5 3 8 7 4 6 2
shared      made one | 4 6 2 7 8 3 5
last owner  made first both second | 2 7 3 8 5 6 4
reference   made b a | 3 6 5 8 4 7 2
array objectmade extra a b | 9 7 6 8 5 4 3
nested      made e c a b d | 12 11 9 2 7 4 8
lazy        made held | 9 4 2 7 8 11 12
chain 10    made 5 10 | 21 20 19 18 17 16 15
chain 31    made 5 10 15 20 25 30 | 56 55 54 53 52 51 50
chain 32    made 5 10 15 20 25 30 | 57 15 16 17 18 19 20
chain 33    made 5 10 15 20 25 30 | 59 58 50 51 52 53 54
chain 34    made 5 10 15 20 25 30 | 61 60 20 19 18 17 16
chain 70    made 5 10 15 20 25 30 35 40 45 50 55 60 65 70 | 123 122 121 120 119 118 117
chain 200   made 5 10 15 20 25 30 35 40 45 50 55 60 65 70 75 80 85 90 95 100 105 110 115 120 125 130 135 140 145 150 155 160 165 170 175 180 185 190 195 200 | 343 342 341 340 339 338 337
chain 1000  made 300 600 900 | 1506 1505 1504 1503 1502 1501 1500
keeper null
inside 
capture throws next from a destructor
end
shared 
