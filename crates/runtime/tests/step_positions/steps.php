<?php
// Each step outside the scalar loop reports from its own line: a warning,
// an exception, a destructor and a backtrace all name where they were.

namespace App;

function where(): string
{
    $out = [];
    foreach (array_slice(debug_backtrace(), 1) as $frame) {
        $name = str_contains($frame['function'], '{closure') ? 'closure' : $frame['function'];
        $out[] = ($frame['class'] ?? '') . ($frame['type'] ?? '') . $name . ':' . ($frame['line'] ?? '-');
    }
    return implode(' < ', $out);
}

set_error_handler(function (int $number, string $message, string $file, int $line): bool {
    echo "  [$line] $message | ", where(), "\n";
    return true;
});

#[\AllowDynamicProperties]
class Box implements \ArrayAccess, \IteratorAggregate
{
    const NAME = 'box';
    public static int $made = 0;
    public int $number = 1;
    public ?Box $next = null;
    public array $items = ['a' => 1];
    public readonly int $fixed;
    private $hidden = 0;
    public function __construct(int $number = 1, public string $label = self::NAME) { $this->number = $number; self::$made++; }
    public function __get($name) { echo "  get $name | ", where(), "\n"; return null; }
    public function __isset($name) { echo "  isset $name | ", where(), "\n"; return true; }
    public function __call($name, $arguments) { echo "  call $name | ", where(), "\n"; return $this; }
    public static function __callStatic($name, $arguments) { echo "  static $name | ", where(), "\n"; }
    public function offsetExists(mixed $offset): bool { echo '  exists | ', where(), "\n"; return true; }
    public function offsetGet(mixed $offset): mixed { echo '  offset | ', where(), "\n"; return $offset; }
    public function offsetSet(mixed $offset, mixed $value): void { echo '  set | ', where(), "\n"; }
    public function offsetUnset(mixed $offset): void { echo '  unset | ', where(), "\n"; }
    public function getIterator(): \Generator { foreach ([1, 2] as $n) { echo '  iterate | ', where(), "\n"; yield $n; } }
    public function __clone() { echo '  clone | ', where(), "\n"; }
    public function takes(int $a, string $b = 'b', ?Box $c = null): static { echo "  takes $a $b | ", where(), "\n"; return $this; }
    public function wrong(): int { return $this->label; }
    public static function late(): string { return static::class . ' | ' . where(); }
    public function __toString(): string { return 'text | ' . where(); }
}
class Loud { public function __construct(public string $name) {} public function __destruct() { echo "  gone $this->name | ", where(), "\n"; } }

function plain($a, $b = [1]) { return where(); }
function typed(int $n): int { return $n; }
function spread(...$all) { return count($all) . ' ' . where(); }
function &refer(array &$list) { $list[] = where(); return $list; }
function numbers(int $upTo) {
    try {
        for ($i = 1; $i <= $upTo; $i++) {
            echo '  yield | ', where(), "\n";
            $got = yield $i => $undefinedInside;
            if ($got) { echo "  got $got\n"; }
        }
    } finally {
        echo '  finally | ', where(), "\n";
    }
    return where();
}
function outer() { yield 0; $r = yield from numbers(2); echo "  $r\n"; }

$steps = [
    'properties' => function (Box $box, array $list) {
        $x = $box
            ->missing;
        $x = $box->next
            ->label;
        $x = isset($box->hidden);
        $box->number =
            'text';
    },
    'readonly' => function (Box $box, array $list) {
        $box->fixed = 1;
    },
    'property numbers' => function (Box $box, array $list) {
        $box->number = PHP_INT_MAX;
        $box->label .= $undefined;
        $box->number
            ++;
    },
    'elements' => function (Box $box, array $list) {
        $x = $list['nothing'];
        $x = $list[
            5];
        $x = $list['deep']['er'];
        $x = $box['key'];
        $x = isset($box['key']);
        $box[] = 1;
        unset($box['key']);
        $x = 'abc'[10];
        $list['text']['x'] = 1;
    },
    'calls' => function (Box $box, array $list) {
        echo '  ', plain(1), "\n";
        echo '  ', spread(...$list), "\n";
        echo '  ', plain(b: 1, a: $undefined), "\n";
        $box->takes(1)->takes(c: $box, a: 2)
            ->takes(...[3, 'x']);
        $box->magic(1);
        Box::magic();
        echo '  ', Box::late(), "\n";
        echo '  ', (new class extends Box {})::late() === '' ? '' : 'late', "\n";
        typed(
            'text');
    },
    'too few' => function (Box $box, array $list) { $box->takes(); },
    'method on null' => function (Box $box, array $list) {
        $box->next
            ->takes(1);
    },
    'dynamic' => function (Box $box, array $list) {
        $name = 'App\plain';
        echo '  ', $name(1), "\n";
        $call = [$box, 'takes'];
        $call(4);
        $made = fn($x) => where();
        echo '  ', $made(1), "\n";
        echo '  ', implode(',', array_map(fn($x) => where(), [1])), "\n";
        $method = 'nothing';
        $class = 'App\Nowhere';
        $box->$method();
        $class::go();
    },
    'return type' => function (Box $box, array $list) { return $box
        ->wrong(); },
    'natives' => function (Box $box, array $list) {
        $x = strlen(...)('abc');
        $x = \hex2bin('abc');
        $x = \strpos('abc', 'b', 1);
        $x = \str_repeat('ab',
            -1);
    },
    'operators' => function (Box $box, array $list) {
        $x = $undefined + 1;
        $x = "a" . $list;
        $x = $box . '';
        echo "  $x\n";
        $x = '5 apples' * 2;
        $x = $list == $undefined;
        $x += [1] ? 1 : 0;
        $x = 1 <=> $undefined;
        $x = 7 % 0;
    },
    'cast' => function (Box $box, array $list) { $x = (string) $list; $x = (int) $box; $x = [...$list, ...$undefined]; },
    'constants' => function (Box $box, array $list) {
        $x = Box::NAME;
        $x = Box::NOTHING;
    },
    'constant' => function (Box $box, array $list) { $x = PHP_VERSION_ID; $x = NOWHERE; },
    'objects' => function (Box $box, array $list) {
        $copy = clone $box;
        $x = $box instanceof Nowhere;
        $x = new Box(number: 3);
        $x = new
            Nowhere;
    },
    'constructor' => function (Box $box, array $list) { $x = new Box('text'); },
    'foreach' => function (Box $box, array $list) {
        foreach ($undefined as $x) {}
        foreach ($box as $k => $x) { echo "  body $x | ", where(), "\n"; }
        foreach ($list as $k => [$x]) { $last = $k; }
        foreach ($list as &$item) { $item = $missing; }
        foreach (numbers(1) as $k => $v) { echo "  $k\n"; break; }
    },
    'generator' => function (Box $box, array $list) {
        $g = outer();
        foreach ($g as $k => $v) { echo "  $k | ", where(), "\n"; }
        $g = numbers(3);
        $g->current();
        $g->send('sent');
        $g->throw(new \LogicException('thrown in'));
    },
    'references' => function (Box $box, array $list) {
        $r = &refer($list);
        echo '  ', $r[array_key_last($r)], "\n";
        $s = &$list['new']['deep'];
        $t = &$box->number;
        $t = 'text';
    },
    'finally' => function (Box $box, array $list) {
        try {
            try { echo '  try | ', where(), "\n"; return 1; }
            finally { echo '  finally | ', where(), "\n"; }
        } finally {
            throw new \RuntimeException(where());
        }
    },
    'destructors' => function (Box $box, array $list) {
        $a = new Loud('a');
        $a = null;
        $b = new Loud('b');
        $b = new Loud('c');
        $list['x'] = new Loud('d');
        unset($list['x']);
        (fn($x) => 1)(new Loud('e'));
        plain(new Loud('f'), $undefined);
        foreach ([new Loud('g')] as $x) {}
        unset($x);
        $x = $list['none'];
    },
];

// More registers than the loop's window holds.
eval('namespace App; function wide(Box $box, array $list) {'
    . implode('', array_map(fn($n) => "\$v$n = $n; ", range(0, 300)))
    . "\n \$x = \$box->next->label; \n\$y = \$v299 + \$undefined;\n plain(1); \$box->takes(\$v7);"
    . "\n foreach (\$list as \$z) { \$v300 .= \$z; }\n return typed(\$v300); }");
$steps['wide'] = wide(...);

// Every step runs with and without a destructor waiting, and again when the
// sites know their classes.
function all(array $steps, string $title): void
{
    foreach ($steps as $name => $step) {
        echo "$title $name\n";
        try {
            $step(new Box(7), ['a' => 1, 'text' => 'abc', 'deep' => null]);
        } catch (\Throwable $error) {
            $trace = [];
            foreach ($error->getTrace() as $frame) {
                $function = str_contains($frame['function'], '{closure') ? 'closure' : $frame['function'];
                $trace[] = $function . ':' . ($frame['line'] ?? '-');
            }
            echo '  ', $error::class, ' [', $error->getLine(), '] ', preg_replace('/(, called)? in .*/', '', $error->getMessage()), ' | ', implode(' < ', $trace), "\n";
        }
    }
}
all($steps, 'first');
all($steps, 'again');
$waiting = new Loud('last');
all($steps, 'guarded');
echo "end\n";
