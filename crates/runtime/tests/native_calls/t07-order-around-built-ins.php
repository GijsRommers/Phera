<?php
class Noisy
{
    public function __construct(public string $name, public mixed $held = null) {}
    public function __destruct() { echo "~{$this->name}\n"; }
}
class Base
{
    public function heard(int $level, string $message): bool { echo static::class, "::heard $message\n"; return true; }
}
class Child extends Base
{
    public function heard(int $level, string $message): bool { echo "Child::heard $message\n"; return true; }
    public function install(): void
    {
        set_error_handler([$this, 'parent::heard']);
        restore_error_handler();
        echo "restored\n";
        set_error_handler([$this, 'Base::heard']);
        restore_error_handler();
        set_exception_handler([$this, 'parent::heard']);
        restore_exception_handler();
    }
}

function shown(Throwable $error): void
{
    foreach ($error->getTrace() as $frame) {
        echo '  ', $frame['class'] ?? '', $frame['type'] ?? '', $frame['function'], '(', count($frame['args'] ?? []), ")\n";
    }
}
function thrower(mixed ...$values): int { throw new Exception('thrown'); }

echo "== handlers\n";
function handlers(): void
{
    set_error_handler(function (int $level, string $message): bool { echo "first: $message\n"; return true; });
    (new Child)->install();
    try {
        set_error_handler([new Child, 'missing']);
    } catch (TypeError $error) {
        echo $error->getMessage(), "\n";
    }
    try {
        set_error_handler([new Child]);
    } catch (TypeError $error) {
        echo $error->getMessage(), "\n";
    }
    echo get_error_handler() instanceof Closure ? "still the first\n" : "changed\n";
    restore_error_handler();
}
handlers();

echo "== buffers\n";
function buffers(): void
{
    set_error_handler(function (int $level, string $message): bool { echo "heard: $message\n"; return true; });
    ob_start(null, null);
    echo 'inside';
    $kept = ob_get_clean();
    echo "[$kept] ", ob_get_level(), "\n";
    ob_start(null, 0, PHP_OUTPUT_HANDLER_STDFLAGS);
    echo 'again';
    $kept = ob_get_clean();
    echo "[$kept]\n";
    restore_error_handler();
}
buffers();

echo "== frames\n";
function frames(): void
{
    $function = new ReflectionFunction('thrower');
    $method = new ReflectionMethod('Throwing', 'run');
    $list = [2, 1];
    $calls = [
        fn() => $function->invoke(1, 2),
        fn() => $function->invokeArgs([1, 2, 3]),
        fn() => $method->invoke(new Throwing, 1),
        fn() => $method->invokeArgs(new Throwing, [1, 2]),
        fn() => array_udiff([1], [2], 'thrower'),
        fn() => array_uintersect([1, 2], [2], 'thrower'),
        fn() => array_diff_ukey([1], [2], 'thrower'),
        fn() => array_walk($list, 'thrower'),
        fn() => call_user_func('thrower', 1),
        fn() => usort($list, 'thrower'),
        fn() => array_map('thrower', [1]),
    ];
    foreach ($calls as $index => $call) {
        try {
            $call();
        } catch (Exception $error) {
            echo $index, "\n";
            shown($error);
        }
    }
}
class Throwing { public function run(mixed ...$values): void { throw new Exception('thrown'); } }
frames();

echo "== extract\n";
function extracted(): void
{
    $first = new Noisy('first', new Noisy('held'));
    $second = [new Noisy('one'), new Noisy('two')];
    $third = new Noisy('third');
    $other = &$third;
    echo extract(['first' => 1, 'second' => 2, 'new' => 3]), " extracted\n";
    echo "$first $second $new\n";
    echo extract(['third' => new Noisy('fourth')]), " extracted\n";
    echo $other->name, "\n";
    echo extract(['other' => null]), " extracted\n";
    $count = new Noisy('result');
    $count = extract(['first' => 5]);
    echo "$count $first\n";
}
extracted();

echo "== compact and define\n";
function kept(): void
{
    $value = new Noisy('compacted');
    $all = compact('value');
    $value = null;
    echo "released\n";
    $all = get_defined_vars();
    echo count($all), "\n";
    $all = func_get_args();
    echo "after\n";
}
kept(new Noisy('argument'));

echo "== method sites\n";
class Slot { public mixed $value = null; public static mixed $shared = null; }
function sites(): void
{
    $property = new ReflectionProperty(Slot::class, 'value');
    $slot = new Slot;
    for ($i = 0; $i < 3; $i++) {
        $property->setValue($slot, new Noisy("set $i", [new Noisy("in $i")]));
        echo "stored $i\n";
    }
    $result = new Noisy('old result');
    $result = $property->getValue($slot);
    echo $result->name, "\n";
    $property->setValue($slot, null);
    echo "emptied\n";
    $result = $property->getName();
    echo "$result\n";
    for ($i = 0; $i < 2; $i++) {
        $list = new ArrayObject([new Noisy("listed $i")]);
        $count = $list->count();
        $list->offsetSet(0, $i);
        echo "$count replaced\n";
        $list = (new ArrayObject([new Noisy("temporary $i")]))->count();
        echo "$list\n";
    }
}
sites();

echo "== the end\n";
