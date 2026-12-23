<?php

// Parameters and answers without a type of their own: compiled code takes the
// type every caller it knows agrees on. These scripts call the same functions
// with something else, in every way the build does not see.

set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    echo "[$level] $message on line $line\n";

    return true;
});

function twice($number)
{
    return $number + $number;
}

function shout($text, $times = 2)
{
    $all = '';
    for ($i = 0; $i < $times; $i++) {
        $all .= $text . '!';
    }

    return $all;
}

function total($items)
{
    $sum = 0;
    foreach ($items as $item) {
        $sum += $item;
    }

    return $sum;
}

function change($items, $value)
{
    $items[] = $value;
    $items['last'] = $value;

    return $items;
}

function known(int $rounds): string
{
    $out = 0;
    $text = '';
    for ($i = 0; $i < $rounds; $i++) {
        $out += twice($i) + total([$i, 2, 3]);
        $text = shout('a', 1) . shout('b');
        $out += count(change([$i], $i));
    }

    return $out . $text;
}

echo known(200), "\n";

// By name, as a callback, and through a first-class callable.
foreach (['twice', 'shout', 'total'] as $name) {
    foreach ([1.5, '4', null, true, PHP_INT_MAX, [1, 2]] as $value) {
        try {
            var_dump($name($value));
        } catch (Throwable $e) {
            echo $e::class, ': ', $e->getMessage(), ' on line ', $e->getLine(), "\n";
            echo $e->getTraceAsString() === '' ? 'no trace' : count($e->getTrace()), "\n";
        }
    }
}
var_dump(array_map('twice', [1, 2.5, '3']));
var_dump(array_map(twice(...), [4, 5.5]));
var_dump(call_user_func_array('shout', ['times' => 3, 'text' => 7]));
var_dump(total((function () {
    yield 1;
    yield 2.5;
})()));
$kept = ['x' => 1];
var_dump(change($kept, 'new'), $kept);
try {
    change('text', 1);
} catch (Throwable $e) {
    echo $e::class, ': ', $e->getMessage(), "\n";
}

// A guess about classes: subclasses fit, others do not.
interface Shape
{
    public function area(): float;

    public function name(): string;
}

abstract class Figure implements Shape
{
    public $label = 'figure';

    public function name(): string
    {
        return static::class . ':' . $this->label;
    }
}

class Square extends Figure
{
    public function __construct(protected $side) {}

    public function area(): float
    {
        return $this->side * $this->side;
    }
}

class Circle extends Figure
{
    public $label = 'circle';

    public function __construct(protected $radius) {}

    public function area(): float
    {
        return 3.0 * $this->radius * $this->radius;
    }
}

class Stranger
{
    public $label = 'stranger';

    public function area()
    {
        return 'wide';
    }

    public function name()
    {
        return ['no', 'text'];
    }
}

class Loud extends Figure
{
    public function __get($name)
    {
        echo "get $name\n";

        return 'magic';
    }

    public function area(): float
    {
        unset($this->label);

        return 1;
    }
}

function describe($shape)
{
    return $shape->name() . '=' . $shape->area() . '/' . $shape->label;
}

function pick($which)
{
    if ($which % 2) {
        $shape = new Square($which);
    } else {
        $shape = new Circle($which);
    }

    return describe($shape) . $shape->area();
}

for ($i = 0; $i < 60; $i++) {
    $last = pick($i);
}
echo $last, "\n";
$call = 'describe';
echo $call(new Loud()), "\n";
foreach ([new Stranger(), null, 'text', new ArrayObject()] as $value) {
    try {
        echo $call($value), "\n";
    } catch (Throwable $e) {
        echo $e::class, ': ', $e->getMessage(), ' on line ', $e->getLine(), "\n";
    }
}

// A guess about a method, whose subclass comes in from outside.
class Node
{
    public $next;

    public function __construct(public $value, $next = null)
    {
        $this->next = $next;
    }

    public function sum($start)
    {
        return $this->next === null ? $start + $this->value : $this->next->sum($start + $this->value);
    }
}

class Odd extends Node
{
    public function sum($start)
    {
        return "odd:$start";
    }
}

$list = null;
for ($i = 0; $i < 50; $i++) {
    $list = new Node($i, $list);
}
var_dump($list->sum(0));
$method = 'sum';
var_dump($list->$method(0.5), (new Node(1, new Odd(2)))->sum(3), [$list, 'sum'](true));
try {
    $list->$method([]);
} catch (TypeError $e) {
    echo $e->getMessage(), ' ', count($e->getTrace()), ' ', $e->getTrace()[0]['function'], "\n";
}
try {
    $list->$method('x');
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}

// Recursion that changes the type on its way down.
function deep($value, $depth)
{
    if ($depth === 0) {
        return $value;
    }

    return deep($depth === 3 ? $value . 'x' : $value, $depth - 1);
}
var_dump(deep(1, 5), deep('a', 2), deep(1.5, 6));

// A parameter a function writes, reads by reference, or never gets.
function rewritten($value)
{
    $copy = &$value;
    $copy .= '-changed';
    unset($copy);

    return $value;
}

function missing($first, $second)
{
    return $first . $second;
}
for ($i = 0; $i < 5; $i++) {
    $text = rewritten('v') . missing('a', 'b');
}
echo $text, "\n";
$call = 'rewritten';
echo $call(12), "\n";
try {
    $call = 'missing';
    $call('only');
} catch (ArgumentCountError $e) {
    echo $e->getMessage() === '' ? 'empty' : 'too few', "\n";
}

// The trace shows what was passed, and destructors run where PHP runs them.
class Told
{
    public function __construct(private $name) {}

    public function __destruct()
    {
        echo "gone {$this->name}\n";
    }
}

function holds($thing, $throw)
{
    if ($throw) {
        throw new RuntimeException('held');
    }

    return 1;
}

function outer($throw)
{
    try {
        $result = holds(new Told('a'), $throw);
        echo "after\n";

        return $result;
    } catch (RuntimeException $e) {
        echo get_debug_type($e->getTrace()[0]['args'][0] ?? null), "\n";
        unset($e);
        echo "caught\n";

        return 2;
    }
}
echo outer(false), outer(true), outer(0), "\n";
