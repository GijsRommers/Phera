--TEST--
array_find and its like, array_walk and static method names call back as in PHP
--FILE--
<?php
// array_find and its like, array_walk and callables that name a static
// method: the arguments, the keys and what stops the walk.
class Tool
{
    public static function double(int $value): int { return $value * 2; }
    public static function show(mixed $value, int|string $key): bool { echo "$key=>$value "; return $value > 1; }
    public static function called(): string { return static::class; }
}
class Child extends Tool {}

function attempt(Closure $call): void
{
    try {
        echo json_encode($call()), "\n";
    } catch (Throwable $error) {
        echo get_class($error), ': ', $error->getMessage(), "\n";
    }
}

$list = ['a' => 1, 'b' => 2, 5 => 3];
for ($round = 0; $round < 2; $round++) {
    foreach (['array_find', 'array_find_key', 'array_any', 'array_all'] as $name) {
        attempt(fn () => $name($list, ['Tool', 'show']));
        attempt(fn () => $name($list, function ($value, $key) { return $key === 5; }));
        attempt(fn () => $name([], fn () => true));
        attempt(fn () => $name($list, function ($value) { throw new LogicException("at $value"); }));
    }
    attempt(fn () => array_map('Tool::double', $list));
    attempt(fn () => array_map(['Child', 'called'], [1]));
    attempt(fn () => array_map('Tool::double', [1, 'x']));
    attempt(fn () => array_map(fn (int ...$all) => count($all) . '/' . array_sum($all), [1, 2]));
}

// The callback may change the array it walks, or replace it.
$walked = [1, 2, 3];
array_walk($walked, function (&$value, $key, $extra) { $value = "$key$value$extra"; }, '!');
echo json_encode($walked), "\n";
$walked = [1, 2, 3];
array_walk($walked, function (&$value, $key) use (&$walked) {
    echo "$key=>$value ";
    if ($key === 0) { unset($walked[1]); $walked[] = 'new'; }
    $value = 'seen';
});
echo json_encode($walked), "\n";
$walked = [1, 2, 3];
$round = 0;
array_walk($walked, function ($value, $key) use (&$walked, &$round) {
    echo "$key=>$value ";
    if ($round++ === 0) { $walked = ['x' => 7, 'y' => 8]; }
});
echo json_encode($walked), "\n";
$walked = [1, 2];
attempt(function () use (&$walked) {
    return array_walk($walked, function () use (&$walked) { $walked = 'no array'; });
});
// An element the callback keeps by reference stays one.
$kept = null;
$walked = [1, 2];
array_walk($walked, function (&$value, $key) use (&$kept) { if ($key === 0) { $kept = &$value; } });
$copy = $walked;
$kept = 'changed';
echo json_encode([$walked, $copy]), "\n";
--EXPECT--
a=>1 b=>2 2
3
null
LogicException: at 1
a=>1 b=>2 "b"
5
null
LogicException: at 1
a=>1 b=>2 true
true
false
LogicException: at 1
a=>1 false
false
true
LogicException: at 1
{"a":2,"b":4,"5":6}
["Child"]
TypeError: Tool::double(): Argument #1 ($value) must be of type int, string given
["1\/1","1\/2"]
a=>1 b=>2 2
3
null
LogicException: at 1
a=>1 b=>2 "b"
5
null
LogicException: at 1
a=>1 b=>2 true
true
false
LogicException: at 1
a=>1 false
false
true
LogicException: at 1
{"a":2,"b":4,"5":6}
["Child"]
TypeError: Tool::double(): Argument #1 ($value) must be of type int, string given
["1\/1","1\/2"]
["01!","12!","23!"]
0=>1 2=>3 3=>new {"0":"seen","2":"seen","3":"seen"}
0=>1 x=>7 y=>8 {"x":7,"y":8}
TypeError: Iterated value is no longer an array or object
[[1,2],[1,2]]
