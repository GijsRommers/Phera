<?php
// Built-ins that call back, called from compiled code. A callback whose frame
// holds more than its variables returns by way of the VM. When it was the last
// one, the built-in is done, and its compiled caller goes on with all of its
// own variables. Every function here therefore uses some after each call.

// A callback with a static variable.

function mapped(array $list): array
{
    $add = function ($x) { static $sum = 0; $sum += $x; return $sum; };
    $first = array_map($add, $list);
    echo "between ";
    $second = array_map($add, $list);
    $pairs = array_map(function ($x, $y) { static $n = 0; return [++$n, $x, $y]; }, $list, $first);
    return [$first, $second, $pairs, $list];
}

function selected(array $list): array
{
    $kept = "kept";
    $odd = array_filter($list, function ($x) { static $n = 0; $n++; return $n % 2; });
    $keys = array_filter($list, function ($k) { static $n = 0; $n += $k; return $n > 0; }, ARRAY_FILTER_USE_KEY);
    $both = array_filter($list, function ($v, $k) { static $n = 0; $n += $v + $k; return $n > 3; }, ARRAY_FILTER_USE_BOTH);
    $sum = array_reduce($list, function ($c, $x) { static $n = 0; $n++; return $c + $x * $n; }, 0);
    return [$kept, $odd, $keys, $both, $sum, $list];
}

function searched(array $list): array
{
    $kept = "kept";
    $found = array_find($list, function ($x) { static $n = 0; return ++$n === 2; });
    $key = array_find_key($list, function ($x) { static $n = 0; return ++$n === 3; });
    $any = array_any($list, function ($x) { static $n = 0; return ++$n > 5; });
    $all = array_all($list, function ($x) { static $n = 0; return ++$n < 5; });
    return [$kept, $found, $key, $any, $all];
}

function ordered(array $list): array
{
    $kept = $list;
    $count = 0;
    usort($list, function ($a, $b) use (&$count) { static $n = 0; $count = ++$n; return $a <=> $b; });
    $byValue = ['x' => 2, 'y' => 1];
    uasort($byValue, function ($a, $b) { static $n = 0; $n++; return $a <=> $b; });
    $byKey = ['b' => 1, 'a' => 2];
    uksort($byKey, function ($a, $b) { static $n = 0; $n++; return strcmp($a, $b); });
    return [$list, $kept, $count > 0, $byValue, $byKey];
}

function walked(array $list): array
{
    $kept = $list;
    array_walk($list, function (&$value, $key, $by) { static $n = 0; $n++; $value = $value * $by + $n; }, 10);
    $seen = [];
    array_walk($kept, function ($value, $key) use (&$seen) { static $n = 0; $seen[] = ++$n . $value; });
    return [$list, $kept, $seen];
}

function replaced(string $text): array
{
    $kept = "kept";
    $one = preg_replace_callback('/\d+/', function ($m) { static $n = 0; $n++; return "<$m[0]:$n>"; }, $text);
    $many = preg_replace_callback_array([
        '/a/' => function ($m) { static $n = 0; return ++$n; },
        '/b/' => function ($m) { static $n = 5; return ++$n; },
    ], $text);
    return [$one, $many, $kept, $text];
}

function applied(array $list): array
{
    $iterator = new ArrayIterator($list);
    $sum = 0;
    $count = iterator_apply($iterator, function () use ($iterator, &$sum) {
        static $n = 0;
        $sum += $iterator->current() * ++$n;
        return true;
    });
    return [$count, $sum, $list];
}

function forwarded(array $list): array
{
    $next = function ($by) { static $n = 0; $n += $by; return $n; };
    $out = [];
    foreach ($list as $x) {
        $out[] = call_user_func($next, $x);
        $out[] = call_user_func_array($next, [$x]);
        $out[] = $next($x);
    }
    return [$out, $list];
}

function total(int $x): int
{
    static $sum = 0;
    return $sum += $x;
}

final class Counter
{
    public static function shared($x) { static $n = 0; return $x . ":" . ++$n; }
    public function own($x) { static $n = 0; return $x . "." . ++$n; }
}

function named(array $list): array
{
    $kept = "kept";
    $counter = new Counter();
    return [
        array_map('total', $list), array_map('Counter::shared', $list), array_map([$counter, 'own'], $list),
        array_map(total(...), $list), array_map($counter->own(...), $list), $kept,
    ];
}

// A callback that throws, from its own code, from a call or after a `finally`.

function checked(int $x): int
{
    return $x === 3 ? throw new RuntimeException("three") : $x;
}

function thrown(array $list, string $how): array
{
    $kept = $how;
    $done = [];
    $calls = [
        'own' => function ($x) use (&$done) { static $n = 0; $n++; if ($x === 3) { throw new RuntimeException("own $n"); } $done[] = $x; return $x; },
        'call' => function ($x) use (&$done) { static $n = 0; $n++; $y = checked($x); $done[] = $y; return $y; },
        'finally' => function ($x) use (&$done) { static $n = 0; try { return checked($x) + $n++; } finally { $done[] = "f$x"; } },
        'caught' => function ($x) use (&$done) { static $n = 0; try { return checked($x) + $n++; } catch (RuntimeException) { return "caught"; } },
    ];
    try {
        $result = match (true) {
            count($list) > 3 => array_filter($list, $calls[$how]),
            default => array_map($calls[$how], $list),
        };
    } catch (RuntimeException $error) {
        $trace = array_map(fn ($call) => $call['function'], $error->getTrace());
        $trace = array_map(fn ($name) => str_starts_with($name, '{closure') ? '{closure}' : $name, $trace);
        $result = $error->getMessage() . " in " . implode(" < ", $trace);
    }
    return [$kept, $result, $done, $list];
}

function thrownWhileSorting(array $list): array
{
    $kept = $list;
    try {
        usort($list, function ($a, $b) { static $n = 0; return ++$n === 2 ? throw new LogicException("sort $n") : $a <=> $b; });
    } catch (LogicException $error) {
        return [$error->getMessage(), $list === $kept];
    }
    return [$list, $kept];
}

// A callback that is a generator function.

function generated(array $list): array
{
    $kept = "kept";
    $made = array_map(function ($x) { static $n = 0; $n++; yield $x; yield $x * $n; }, $list);
    $values = array_map(fn ($generator) => iterator_to_array($generator, false), $made);
    $true = array_filter($list, function ($x) { yield $x; });
    return [$values, count($true), $kept];
}

// A built-in in the callback of another one.

function nested(array $rows): array
{
    $kept = count($rows);
    $sums = array_map(function ($row) {
        static $n = 0;
        $twice = array_map(function ($x) { static $m = 0; $m++; return $x * 2 + $m; }, $row);
        usort($twice, function ($a, $b) { static $k = 0; $k++; return $b <=> $a; });
        $text = preg_replace_callback('/\d/', function ($m) { static $q = 0; return $m[0] . ++$q; }, implode(",", $twice));
        return [++$n, $twice, $text, array_reduce($twice, function ($c, $x) { static $z = 0; $z++; return $c + $x; }, 0)];
    }, $rows);
    return [$sums, $kept];
}

// A destructor as the last thing that happens in the callback.

final class Loud
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "~", $this->name, " "; }
}

function destroyed(array $list): array
{
    $kept = "kept";
    $lengths = array_map(function ($x) { $loud = new Loud("m$x"); return strlen($loud->name) + $x; }, $list);
    echo "| ";
    $some = array_filter($list, function ($x) { static $n = 0; $loud = new Loud("f" . ++$n); return $x > 1; });
    echo "| ";
    usort($list, function ($a, $b) { $loud = new Loud("s"); return $a <=> $b; });
    echo "| ";
    $text = preg_replace_callback('/./', function ($m) { $loud = new Loud("p$m[0]"); return "$m[0]$m[0]"; }, "ab");
    echo "| ";
    foreach ($list as $x) {
        $last = call_user_func(function ($x) { $loud = new Loud("c$x"); return $x; }, $x);
    }
    return [$lengths, $some, $list, $text, $last, $kept];
}

// A built-in that waits for a string, or whose last callback warns.

final class Text
{
    public function __construct(private string $text) {}
    public function __toString(): string { static $n = 0; return $this->text . ++$n; }
}

function converted(array $list): array
{
    $kept = "kept";
    $texts = array_map(fn ($x) => new Text("t$x"), $list);
    $lengths = array_map(function (string $x) { static $n = 0; $n++; return $x . $n; }, $texts);
    $made = preg_replace_callback('/\d/', function ($m) { static $n = 0; $n++; return new Text("r"); }, "a1b2");
    return [$lengths, $made, $kept, $list];
}

function strings(array $list): array
{
    return array_map(function (string $x): string { $y = $x . "!"; return $y; }, $list);
}

function waited(): array
{
    $kept = "kept";
    $first = strings([new Text("a"), 1, new Text("b"), 2.5]);
    $middle = strings([1, new Text("c"), 2]);
    $last = strings([1, new Text("d")]);
    $only = array_filter([new Text("e")], function (string $x) { static $n = 0; return ++$n; });
    $joined = array_reduce([new Text("f"), "g"], fn (string $all, string $x) => $all . $x, new Text("h"));
    return [$first, $middle, $last, count($only), $joined, sortedTexts([new Text("z"), new Text("y"), "x"]), $kept];
}

function sortedTexts(array $list): string
{
    usort($list, function (string $a, string $b) { static $n = 0; $n++; return $a[0] <=> $b[0]; });
    return implode(",", array_map(fn ($x) => ((string) $x)[0], $list));
}

final class Broken
{
    public function __toString(): string { throw new LogicException("broken"); }
}

function broken(): array
{
    $kept = "kept";
    $caught = [];
    foreach ([[new Broken()], [1, new Broken()], [1, new Broken(), 2], [[]], [1, []]] as $list) {
        try {
            $caught[] = strings($list);
        } catch (LogicException $error) {
            $caught[] = $error->getMessage() . " " . count($error->getTrace());
        } catch (TypeError $error) {
            $caught[] = "type " . count($error->getTrace());
        }
    }
    try {
        $caught[] = preg_replace_callback('/./', function ($m) { static $n = 0; return new Broken(); }, "a");
    } catch (LogicException $error) {
        $caught[] = $error->getMessage();
    }
    return [$caught, $kept];
}

function outer(): array
{
    $before = "before";
    return [waited(), broken(), $before];
}

function warned(array $list): array
{
    $kept = "kept";
    $seen = [];
    set_error_handler(function ($level, $message) use (&$seen) { static $n = 0; $seen[] = ++$n . $message; return true; });
    $values = array_map(function ($x) { static $n = 0; $n++; return $missing ?? $x + $n + (int) $undefined; }, $list);
    $some = array_filter($list, function ($x) { static $n = 0; $n++; return $undefined; });
    restore_error_handler();
    return [$values, $some, $seen, $kept, $list];
}

for ($round = 0; $round < 2; $round++) {
    echo json_encode(mapped([3, 1, 2])), "\n";
    echo json_encode(selected([3, 1, 2])), "\n";
    echo json_encode(searched([3, 1, 2])), "\n";
    echo json_encode(ordered([3, 1, 2])), "\n";
    echo json_encode(walked([3, 1, 2])), "\n";
    echo json_encode(replaced("a1 b22 a3")), "\n";
    echo json_encode(applied([3, 1, 2])), "\n";
    echo json_encode(forwarded([3, 1, 2])), "\n";
    echo json_encode(named([3, 1, 2])), "\n";
    foreach (['own', 'call', 'finally', 'caught'] as $how) {
        echo json_encode(thrown([1, 2, 3], $how)), "\n";
        echo json_encode(thrown([1, 3, 2, 1], $how)), "\n";
        echo json_encode(thrown([1, 2], $how)), "\n";
    }
    echo json_encode(thrownWhileSorting([3, 1, 2])), "\n";
    echo json_encode(generated([3, 1, 2])), "\n";
    echo json_encode(nested([[1, 2], [3], []])), "\n";
    echo json_encode(destroyed([3, 1, 2])), "\n";
    echo json_encode(converted([3, 1, 2])), "\n";
    echo json_encode(outer()), "\n";
    echo json_encode(warned([3, 1, 2])), "\n";
}
