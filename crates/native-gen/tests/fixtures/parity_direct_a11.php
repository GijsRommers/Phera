<?php
// A11: borrowed parameters, arrays written in locals, property writes.

namespace A11;

// ---- Borrowed parameters ------------------------------------------------

function first_key(array $items) {
    foreach ($items as $key => $value) {
        return $key;
    }
    return null;
}

function same(array $items) { return $items; }

function pick(array $items, $key) { return $items[$key] ?? 'none'; }

function chain(array $items, $key) { return pick(same($items), $key); }

function halve(float $x) { return $x / 2; }

function name_of(Box $box) { return $box->name; }

function with_default($value = 'dflt') { return $value; }

function twice(string $a, string $b) { return $a . '|' . $b; }

// ---- Arrays written in locals -------------------------------------------

function build($k, $v) {
    $a = [];
    $a[$k] = $v;
    $a[] = $v;
    return $a;
}

function literal($k, $v) {
    return ['x' => $v, $k => $v, $v, 'tail'];
}

function grow(array $base, $v) {
    $base[] = $v;
    $base['last'] = $v;
    return $base;
}

function self_append(array $a) {
    $a[] = $a;
    return \count($a);
}

function overwrite(array $a, $k) {
    $a[$k] = 'new';
    return $a;
}

// ---- Property writes ----------------------------------------------------

class Box
{
    public $name = 'box';
    public int $count = 0;
    public float $ratio = 0.5;
    public ?Box $next = null;
    public string $label = '';
    public $untouched;

    public function setName($name) { $this->name = $name; return $this; }

    public function setRatio($ratio): void { $this->ratio = $ratio; }

    public function setNext(?Box $next) { $this->next = $next; return $this; }

    public function setLabel($label) { $this->label = $label; return $this; }

    public function bump() { $this->count = $this->count + 1; return $this; }

    public function setAll($name, $count, $label)
    {
        $this->name = $name;
        $this->count = $count;
        $this->label = $label;
        return $this;
    }

    // A call of a form that writes, then nothing that can restart.
    public function bumpTwice() { $this->bump(); return $this; }

    // A call of a form that writes, then a restart (`new`): the call must
    // not be made twice.
    public function bumpThenNew()
    {
        $this->bump();
        $made = new \stdClass();
        return $this;
    }

    // A write followed by a call: the write restarts.
    public function renameAndBump($name)
    {
        $this->name = $name;
        $this->bump();
        return $this;
    }

    // The result of one write is the value of the next.
    public function setBoth($value) { $this->name = $this->label = $value; return $this; }

    public function done(): bool { $this->label = 'done'; return true; }

    public function nothing(): ?int { $this->label = 'nothing'; return null; }

    public function fluent(): static { $this->label = 'fluent'; return $this; }

    public function __clone(): void { $this->count = 100; }
}

function set_on(Box $box, $name) { $box->name = $name; return $box; }

class Point
{
    public function __construct(public int $x, public ?Point $parent, public $tag) {}
}

class Locked
{
    public readonly int $id;
    public private(set) string $owner = 'me';

    public function __construct(int $id) { $this->id = $id; }

    public function retry(int $id) { $this->id = $id; return $this; }

    public function own($owner) { $this->owner = $owner; return $this; }
}

class Hooked
{
    public string $value = '' {
        set(string $value) { $this->value = strtoupper($value); }
    }

    public function put($value) { $this->value = $value; return $this; }
}

class Magic
{
    private array $data = [];

    public function __set($name, $value) { echo "__set($name)\n"; $this->data[$name] = $value; }

    public function __get($name) { return $this->data[$name] ?? null; }

    public function put($value) { $this->hidden = $value; return $this; }
}

class Dyn
{
    public function put($value) { $this->made = $value; return $this; }
}

class Noisy
{
    public function __construct(public $name) {}

    public function __destruct() { echo "destruct {$this->name}\n"; }
}

class Holder
{
    public $item;

    public function hold($item) { $this->item = $item; return $this; }
}

class Lazy
{
    public $value = 0;

    public function __construct() { echo "init lazy\n"; $this->value = 1; }

    public function set($value) { $this->value = $value; return $this; }
}

// ---- Driver -------------------------------------------------------------

function run(): void
{
    $items = ['a' => 1, 'b' => 2, 7 => 'seven'];
    for ($i = 0; $i < 3; $i++) {
        echo first_key($items), ' ', pick($items, 'b'), ' ', pick($items, 'zz'), ' ', chain($items, 7), "\n";
        echo halve(3), ' ', halve(5.0), ' ', with_default(), ' ', with_default('given'), ' ', twice('x', 'x'), "\n";
    }
    $copy = same($items);
    $copy['a'] = 'changed';
    echo $items['a'], ' ', $copy['a'], "\n";
    echo name_of(new Box()), "\n";
    try {
        twice('a', []);
    } catch (\TypeError $e) {
        echo \get_class($e), ': ', \strstr($e->getMessage(), ', called', true), "\n";
    }

    for ($i = 0; $i < 3; $i++) {
        echo \json_encode(build('k', $i)), ' ', \json_encode(build(5, 'v')), ' ', \json_encode(build('5', 'v')), "\n";
        echo \json_encode(literal('k', $i)), ' ', \json_encode(literal(3, 'v')), "\n";
    }
    echo \json_encode(build(true, 'bool')), ' ', \json_encode(build(null, 'null')), "\n";
    echo \json_encode(build(1.5, 'float')), "\n";
    $base = [1, 2];
    $grown = grow($base, 3);
    echo \json_encode($base), ' ', \json_encode($grown), ' ', self_append([1, 2]), "\n";
    $x = 'old';
    $withRef = [&$x, 'plain'];
    $changed = overwrite($withRef, 0);
    echo $x, ' ', \json_encode($changed), "\n";
    $full = [\PHP_INT_MAX => 'max'];
    try {
        echo \json_encode(grow($full, 'next')), "\n";
    } catch (\Error $e) {
        echo \get_class($e), ': ', $e->getMessage(), "\n";
    }

    $box = new Box();
    for ($i = 0; $i < 3; $i++) {
        $box->setName("n$i")->setLabel("l$i")->bump();
        $box->setRatio($i);
    }
    echo $box->name, ' ', $box->label, ' ', $box->count, ' ', \var_export($box->ratio, true), "\n";
    $box->setRatio(2.25);
    $box->setNext(new Box());
    $box->setNext(null);
    echo \var_export($box->ratio, true), ' ', \var_export($box->next, true), "\n";
    try {
        $box->setLabel([]);
    } catch (\TypeError $e) {
        echo \get_class($e), ': ', $e->getMessage(), "\n";
    }
    $box->setLabel(42);
    \var_dump($box->label);
    try {
        $box->setAll('all', 'not a number', 'label');
    } catch (\TypeError $e) {
        echo \get_class($e), ': ', $e->getMessage(), "\n";
    }
    echo $box->name, ' ', $box->count, ' ', $box->label, "\n";
    $box->setAll('all', 7, 'L');
    echo $box->name, ' ', $box->count, ' ', $box->label, "\n";
    $start = $box->count;
    for ($i = 0; $i < 3; $i++) {
        $box->bumpTwice();
        $box->bumpThenNew();
        $box->renameAndBump("r$i");
    }
    echo $box->count - $start, ' ', $box->name, "\n";
    for ($i = 0; $i < 3; $i++) {
        $box->setBoth("both$i");
    }
    echo $box->name, ' ', $box->label, "\n";
    \var_dump($box->done(), $box->label, $box->nothing(), $box->label, $box->fluent() === $box, $box->label);
    $clone = clone $box;
    echo $clone->count, ' ', $box->count, "\n";
    unset($box->untouched);
    $box->setName('after-unset');
    echo $box->name, "\n";
    $ref = &$box->name;
    $box->setName('through-ref');
    echo $ref, "\n";
    unset($ref);

    $other = new Box();
    for ($i = 0; $i < 3; $i++) {
        set_on($other, "o$i");
    }
    echo $other->name, "\n";

    for ($i = 0; $i < 3; $i++) {
        $p = new Point($i, null, 'tag');
        $q = new Point(10, $p, [$i]);
        echo $q->x, ' ', $q->parent->x, ' ', \json_encode($q->tag), "\n";
    }

    $locked = new Locked(1);
    try {
        $locked->retry(2);
    } catch (\Error $e) {
        echo \get_class($e), ': ', $e->getMessage(), "\n";
    }
    $locked->own('you');
    echo $locked->id, ' ', $locked->owner, "\n";

    $hooked = new Hooked();
    echo $hooked->put('abc')->value, "\n";

    $magic = new Magic();
    $magic->put('secret');
    echo $magic->hidden, "\n";

    $dyn = new Dyn();
    $dyn->put('made');
    echo $dyn->made, "\n";

    $reflection = new \ReflectionClass(Lazy::class);
    $lazy = $reflection->newLazyGhost(function (Lazy $object) {
        $object->__construct();
    });
    echo "lazy made\n";
    $lazy->set(5);
    echo $lazy->value, "\n";

    $holder = new Holder();
    $holder->hold('plain');
    $holder->hold(new Noisy('first'));
    $holder->hold(new Noisy('second'));
    $holder->hold('plain again');
    echo "held\n";
    for ($i = 0; $i < 3; $i++) {
        $holder->hold($i);
    }
    echo $holder->item, "\n";
}

run();
echo "done\n";
