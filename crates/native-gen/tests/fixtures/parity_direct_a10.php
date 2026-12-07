<?php
// A10: loops in direct forms (with the loop budget), read-only built-ins
// called by name, native methods that only read, and property reads that
// switch classes. Generated with `NativeBodies::Callers`: only functions
// with a direct form and their callers get native code.

namespace A10;

trait Greets {}
trait Counts {}

class Base
{
    use Greets;

    public int $n = 1;
    public string $label = 'base';
    public ?int $late;

    public function __construct(int $n = 1)
    {
        $this->n = $n;
    }

    public function n()
    {
        return $this->n;
    }

    public function label()
    {
        return $this->label;
    }

    public function late()
    {
        return $this->late;
    }
}

class Child extends Base
{
    use Counts;

    public string $label = 'child';
    public int $extra = 7;
}

class Magic extends Base
{
    public function __get($name)
    {
        echo "__get($name)\n";
        return 42;
    }
}

class Stamp extends \DateTimeImmutable
{
    public function format(string $format): string
    {
        return 'stamp:' . parent::format($format);
    }
}

// `for` loop: IncLocalJump back to the test.
function sum_to($n)
{
    $total = 0;
    for ($i = 1; $i <= $n; $i++) {
        $total += $i;
    }
    return $total;
}

// `while` loop with a forward exit and a jump back.
function digits($n)
{
    $count = 0;
    while ($n > 0) {
        $n = intdiv($n, 10);
        $count++;
    }
    return $count;
}

// `do ... while`: a conditional jump back.
function halvings($n)
{
    $steps = 0;
    do {
        $n = $n >> 1;
        $steps++;
    } while ($n > 1);
    return $steps;
}

// Overflow inside the loop: PHP turns the sum into a float, the form
// restarts and the canonical code does it.
function grow($start, $times)
{
    for ($k = 0; $k < $times; $k++) {
        $start = $start + $start;
    }
    return $start;
}

// `for (;;)`: the increment jumps back to the top (`IncLocalJump`).
function open_for($from, $n)
{
    $s = 0;
    for ($i = $from; ; $i++) {
        if ($i >= $n) {
            break;
        }
        $s += 2;
    }
    return $s;
}

// The counter itself overflows.
function count_up($from)
{
    $i = $from;
    for ($j = 0; $j < 4; $j++) {
        $i++;
    }
    return $i;
}

// More rounds than the loop budget: the form restarts and the canonical
// code finishes the loop.
function long_sum($n)
{
    $total = 0;
    for ($i = 0; $i < $n; $i++) {
        $total += $i & 3;
    }
    return $total;
}

// A nested loop and a `foreach`.
function grid($rows, $cols, $weights)
{
    $total = 0;
    for ($r = 0; $r < $rows; $r++) {
        for ($c = 0; $c < $cols; $c++) {
            foreach ($weights as $w) {
                $total += $r * $c * $w;
            }
        }
    }
    return $total;
}

// Mostly an early return, with a loop that jumps back past a `try` below.
function cached_or_search($key, $table)
{
    $hits = ['fast' => 'hit'];
    if (array_key_exists($key, $hits)) {
        return $hits[$key];
    }
    try {
        $i = 0;
        do {
            if (($table[$i] ?? null) === $key) {
                return "found@$i";
            }
            $i++;
        } while ($i < count($table));
    } catch (\Throwable $e) {
        return 'caught';
    }
    return 'none';
}

// Built-ins by name inside a namespace: the namespace fallback reaches the
// global function.
function traits_of($class)
{
    return class_uses($class) ?: [];
}

function traits_recursive($class)
{
    $traits = class_uses($class) ?: [];
    foreach ($traits as $trait) {
        $traits += traits_recursive($trait);
    }
    return $traits;
}

function has_method($target, $method)
{
    return method_exists($target, $method);
}

function object_id($object)
{
    return spl_object_id($object);
}

function class_of($object)
{
    return get_class($object);
}

function nullish($value)
{
    return is_null($value);
}

function keys_of($array)
{
    return array_keys($array);
}

// A namespaced function shadows the global one once it is declared.
function shout($text)
{
    return strtoupper($text);
}

// Native methods that only read.
function seen($map, $object)
{
    return $map->offsetExists($object) ? $map->offsetGet($object) : 'unseen';
}

function stored($map, $object)
{
    return $map->offsetGet($object);
}

function year_of($date)
{
    return $date->format('Y');
}

// Property reads on `$this` and on objects of several classes.
function n_of($object)
{
    return $object->n();
}

function label_of($object)
{
    return $object->label();
}

function late_of($object)
{
    return $object->late();
}

function extra_of($object)
{
    return $object->extra;
}

// The caller: a loop in a function (not `{main}`) calling direct forms.
function drive($objects, $rounds)
{
    $total = 0;
    for ($i = 0; $i < $rounds; $i++) {
        foreach ($objects as $object) {
            $total += n_of($object) + sum_to(3);
        }
    }
    return $total;
}

function run()
{
    spl_autoload_register(function ($class) {
        echo "autoload $class\n";
        if ($class === 'A10\\Later') {
            eval('namespace A10; trait LaterTrait {} class Later { use LaterTrait; }');
        }
    });

    for ($round = 0; $round < 3; $round++) {
        echo sum_to(10), ' ', sum_to(0), ' ', digits(12345), ' ', halvings(1000), "\n";
    }
    var_dump(grow(1, 10), grow(PHP_INT_MAX >> 2, 3), grow(1.5, 2));
    var_dump(count_up(PHP_INT_MAX - 5), count_up(PHP_INT_MAX - 2), count_up(1.5));
    var_dump(open_for(0, 10), open_for(5, 1), open_for('a', 'c'), open_for(0.5, 3));
    var_dump(long_sum(10), long_sum(20000), long_sum(40000));
    echo grid(3, 4, [1, 2]), ' ', grid(0, 4, [1]), "\n";
    echo cached_or_search('fast', []), ' ', cached_or_search('b', ['a', 'b']), ' ', cached_or_search('z', ['a']), "\n";
    // A string counter: `$i++` on a string is the canonical path's.
    echo sum_to('3'), "\n";

    for ($round = 0; $round < 2; $round++) {
        echo implode(',', traits_of(new Child())), ' | ', implode(',', traits_of('A10\\Base')), "\n";
        echo implode(',', traits_recursive('A10\\Child')), "\n";
        var_dump(has_method(new Child(), 'label'), has_method('A10\\Base', 'missing'), has_method('A10\\Child', 'N'));
        var_dump(class_of(new Child()), nullish(null), nullish(0), keys_of(['a' => 1, 'b' => 2]));
    }
    // A class that is not loaded yet: the autoloader runs once, from the
    // canonical call.
    echo implode(',', traits_of('A10\\Later')), "\n";
    echo implode(',', traits_of('A10\\Later')), "\n";
    try {
        traits_of('A10\\Nowhere');
    } catch (\Throwable $e) {
        echo get_class($e), "\n";
    }
    var_dump(traits_of('A10\\Nowhere2'));
    $one = new Base();
    $two = new Base();
    var_dump(object_id($one) === spl_object_id($one), object_id($one) !== object_id($two));

    echo shout('quiet'), "\n";
    eval('namespace A10; function strtoupper($text) { return "shadowed:" . $text; }');
    echo shout('quiet'), "\n";

    $map = new \WeakMap();
    $key = new Base(5);
    $other = new Base(6);
    $map[$key] = 'first';
    for ($round = 0; $round < 2; $round++) {
        echo seen($map, $key), ' ', seen($map, $other), ' ', stored($map, $key), "\n";
    }
    try {
        stored($map, $other);
    } catch (\Error $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    $date = new \DateTimeImmutable('2026-12-07 10:00:00', new \DateTimeZone('UTC'));
    $stamp = new Stamp('2025-01-02 03:04:05', new \DateTimeZone('UTC'));
    for ($round = 0; $round < 2; $round++) {
        echo year_of($date), ' ', year_of($stamp), "\n";
    }

    $objects = [new Base(2), new Child(3), new Base(4), new Child(5)];
    for ($round = 0; $round < 2; $round++) {
        foreach ($objects as $object) {
            echo n_of($object), ':', label_of($object), ' ';
        }
        echo "\n";
    }
    echo drive($objects, 3), "\n";
    $magic = new Magic(9);
    echo n_of($magic), ' ', extra_of(new Child()), "\n";
    try {
        echo extra_of(new Base()), "\n";
    } catch (\Throwable $e) {
        echo get_class($e), "\n";
    }
    echo extra_of($magic), "\n";
    try {
        var_dump(late_of(new Base()));
    } catch (\Error $e) {
        echo $e->getMessage(), "\n";
    }
    $late = new Child();
    $late->late = null;
    var_dump(late_of($late));
    $late->late = 3;
    var_dump(late_of($late));
    unset($late->n);
    try {
        var_dump(n_of($late));
    } catch (\Error $e) {
        echo $e->getMessage(), "\n";
    }
    echo "done\n";
}

run();
