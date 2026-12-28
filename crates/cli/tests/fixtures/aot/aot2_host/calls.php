<?php
// Methods a class does not have, and what a call reads before its arguments
// run.

function trace() {
    foreach (debug_backtrace() as $frame) {
        echo ' ', $frame['class'] ?? '', $frame['type'] ?? '', $frame['function'], json_encode($frame['args'] ?? null);
    }
    echo "\n";
}
class Magic {
    public $log = [];
    public function __call($name, $arguments) {
        $this->log[] = $name;
        return $name . '(' . implode(',', $arguments) . ')';
    }
    public static function __callStatic($name, $arguments) {
        return static::class . '::' . $name . count($arguments);
    }
    private function hidden() {
        return 'hidden';
    }
    public function inside() {
        return $this->hidden() . $this->absent(1) . self::absent(2) . Magic::other();
    }
}
class Child extends Magic {
    public function inside() {
        return $this->hidden(3) . parent::inside();
    }
}
class Tracer {
    public function __call(string $name, array $arguments) {
        trace();
        return $this;
    }
    public static function __callStatic(string $name, array $arguments) {
        trace();
    }
}
class Picky {
    public function __call(string $name, array $arguments): int {
        if ($name === 'fails') {
            throw new LogicException("$name failed");
        }
        return $arguments[0] ?? 0;
    }
}
function asks(Magic $magic) {
    $one = $magic->first(1, 'two');
    $two = $magic->Second();
    $name = 'dynamic';
    $three = $magic->$name(...[4, 5]);
    return "$one $two $three " . Magic::other(1, 2) . ' ' . Child::third() . ' ' . $magic->inside();
}
for ($i = 0; $i < 3; $i++) {
    echo asks(new Magic), "\n", asks(new Child), "\n";
}
$magic = new Magic;
asks($magic);
echo implode(' ', $magic->log), "\n";

function traced(Tracer $tracer) {
    $tracer->one(1, [2])->two();
    Tracer::three('x');
    $name = 'four';
    $tracer->$name(...['y']);
}
traced(new Tracer);

function picky(Picky $picky) {
    echo $picky->gives(7), $picky->none(), "\n";
    foreach (['fails', 'gives'] as $name) {
        try {
            echo $picky->$name('text'), "\n";
        } catch (Throwable $e) {
            echo get_class($e), ' ', $e->getMessage(), "\n";
        }
    }
    try {
        $picky->fails();
    } catch (LogicException $e) {
        echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n";
    }
}
picky(new Picky);

class Named {
    public function __construct(public string $id) {}
    public function show($left, $right) {
        return "$this->id $left $right\n";
    }
}
function replaces(&$target) {
    $target = new Named('new');
    return 'left';
}
function first($value) {
    return $value;
}
function order() {
    $target = new Named('old');
    echo $target->show(replaces($target), first('right'));
    $value = 'before';
    echo first($target)->show($value, changes($value));
    echo $target->show($value, first($value));
}
function changes(&$value) {
    $value = 'after';
    return 'changed';
}
order();
