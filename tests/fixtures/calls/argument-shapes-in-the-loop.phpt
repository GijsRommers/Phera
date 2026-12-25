--TEST--
Variadic, spread, named and surplus arguments behave the same at every call
--FILE--
<?php
// Variadics, spreads, names and surplus arguments, first and repeated calls.
class Noisy
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "destruct {$this->name}\n"; }
}
class Target
{
    public array $rest;
    public function __construct(public int $a = 1, string ...$rest) { $this->rest = $rest; }
    public function join(string $glue, ...$parts) { return implode($glue, $parts) . '|' . implode($glue, array_keys($parts)); }
    public static function count(int ...$values): int { return count($values); }
    public function forward(string $method, mixed ...$arguments) { return $this->$method(...$arguments); }
}
function collect(...$all) { return $all; }
function mixture($a, $b = 'B', ...$rest) { return [$a, $b, $rest, func_num_args(), func_get_args()]; }
function changed($a, $b = 2) { $a = 'changed'; return func_get_args(); }
function named(int $a, int $b = 2, int $c = 3) { return "$a-$b-$c"; }
function typed(int ...$values) { return $values; }
function &increment(array &$list) { $list[] = count($list); return $list; }
function increments(&...$values) { foreach ($values as &$value) { $value++; } }
function show(mixed $value): void { echo json_encode($value), "\n"; }
function attempt(Closure $call): void
{
    try {
        show($call());
    } catch (Error $error) {
        echo get_class($error), ': ', preg_replace('/ in \S+ on line \d+/', ' in FILE', $error->getMessage()), "\n";
    }
}

function run(): void
{
    $list = [1, 2, 3];
    $keyed = ['b' => 20, 'a' => 10];
    $target = new Target();
    for ($round = 0; $round < 2; $round++) {
        show(collect());
        show(collect(1, 'two', null));
        show(collect(...$list));
        show(collect(0, ...$list, ...[4, 5]));
        show(collect(...$keyed, z: 1));
        show(mixture(1));
        show(mixture(1, 2, 3, 4));
        show(mixture(b: 'named', a: 'first'));
        show(mixture(1, 2, 3, extra: 4));
        show(changed(1));
        show(changed(1, 2, 3));
        show(named(1, c: 30));
        show(named(...$keyed));
        show(named(1, ...['c' => 7]));
        show($target->join('-', 'x', 'y', ...['k' => 'z']));
        show(Target::count(...$list));
        show($target->forward('join', '+', 1, 2));
        show((new Target(5, 'r', named: 's'))->rest);

        $shared = $list;
        $copy = collect(...$shared);
        $copy[] = 'only the copy';
        show([$shared, count($copy)]);
        $x = 1;
        $y = 5;
        increments($x, $y);
        $numbers = [1, 2];
        $before = $numbers;
        increments(...$numbers);
        show([$x, $y, $numbers, $before]);

        attempt(fn () => typed(1, '2', 3.0));
        attempt(fn () => typed(1, 'two'));
        attempt(fn () => named());
        attempt(fn () => named(b: 1));
        attempt(fn () => named(1, a: 2));
        attempt(fn () => named(1, unknown: 2));
        attempt(fn () => named(...['a' => 1], ...[5]));
        attempt(fn () => collect(...['a' => 1, 0 => 2]));
        attempt(fn () => collect(...5));

        echo count(collect(new Noisy('first'), new Noisy('second'))), "\n";
        changed(1, 2, new Noisy('surplus'));
        echo "after\n";
    }
}
run();
--EXPECT--
[]
[1,"two",null]
[1,2,3]
[0,1,2,3,4,5]
{"b":20,"a":10,"z":1}
[1,"B",[],1,[1]]
[1,2,[3,4],4,[1,2,3,4]]
["first","named",[],2,["first","named"]]
[1,2,{"0":3,"extra":4},3,[1,2,3]]
["changed"]
["changed",2,3]
"1-2-30"
"10-20-3"
"1-2-7"
"x-y-z|0-1-k"
3
"1+2|0+1"
{"0":"r","named":"s"}
[[1,2,3],4]
[2,6,[2,3],[1,2]]
[1,2,3]
TypeError: typed(): Argument #2 must be of type int, string given, called in FILE
ArgumentCountError: Too few arguments to function named(), 0 passed in FILE and at least 1 expected
ArgumentCountError: named(): Argument #1 ($a) not passed
Error: Named parameter $a overwrites previous argument
Error: Unknown named parameter $unknown
"1-5-3"
Error: Cannot use positional argument after named argument during unpacking
TypeError: Only arrays and Traversables can be unpacked, int given
destruct first
destruct second
2
destruct surplus
after
[]
[1,"two",null]
[1,2,3]
[0,1,2,3,4,5]
{"b":20,"a":10,"z":1}
[1,"B",[],1,[1]]
[1,2,[3,4],4,[1,2,3,4]]
["first","named",[],2,["first","named"]]
[1,2,{"0":3,"extra":4},3,[1,2,3]]
["changed"]
["changed",2,3]
"1-2-30"
"10-20-3"
"1-2-7"
"x-y-z|0-1-k"
3
"1+2|0+1"
{"0":"r","named":"s"}
[[1,2,3],4]
[2,6,[2,3],[1,2]]
[1,2,3]
TypeError: typed(): Argument #2 must be of type int, string given, called in FILE
ArgumentCountError: Too few arguments to function named(), 0 passed in FILE and at least 1 expected
ArgumentCountError: named(): Argument #1 ($a) not passed
Error: Named parameter $a overwrites previous argument
Error: Unknown named parameter $unknown
"1-5-3"
Error: Cannot use positional argument after named argument during unpacking
TypeError: Only arrays and Traversables can be unpacked, int given
destruct first
destruct second
2
destruct surplus
after
