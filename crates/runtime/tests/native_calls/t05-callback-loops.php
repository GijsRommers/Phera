<?php
// Built-in functions that call back: what a trace taken inside the
// callback shows of them, and what the callback sees of a variable that
// is being sorted.
class Tag { function __construct(public string $name) {} function __destruct() { echo "gone $this->name\n"; } }
function frames(string $label): void
{
    echo $label, "\n";
    foreach (array_slice(debug_backtrace(), 1) as $frame) {
        echo '  ', $frame['function'], ' ', $frame['line'] ?? '-', ' ', json_encode(array_map(
            fn($value) => $value instanceof Closure ? 'closure' : $value, $frame['args'] ?? [])), "\n";
    }
}
$list = [3, 1, 2];
array_filter($list, function ($value) { if ($value === 1) { frames('filter'); } return $value > 1; });
array_filter(['a' => 1, 'b' => 2], function ($key) { if ($key === 'b') { frames('filter key'); } return true; }, ARRAY_FILTER_USE_KEY);
array_filter(['a' => 1], function ($value, $key) { frames("filter $key"); return true; }, ARRAY_FILTER_USE_BOTH);
echo array_reduce($list, function ($sum, $value) { if ($value === 2) { frames('reduce'); } return $sum + $value; }, 10), "\n";
$seen = false;
usort($list, function ($a, $b) use (&$list, &$seen) {
    if (!$seen) { $seen = true; frames('usort'); $list[] = 9; frames('usort changed'); }
    return $a <=> $b;
});
echo json_encode($list), "\n";
$map = ['b' => 2, 'a' => 1];
uksort($map, function ($a, $b) { static $once = 0; if (!$once++) { frames('uksort'); } return strcmp($a, $b); });
uasort($map, function ($a, $b) { static $once = 0; if (!$once++) { frames('uasort'); } return $b - $a; });
echo json_encode($map), "\n";
foreach (['array_filter', 'array_reduce'] as $name) {
    try {
        $name([new Tag("$name 1"), new Tag("$name 2")], function (...$values) { throw new LogicException('stop'); });
    } catch (LogicException $error) {
        foreach ($error->getTrace() as $frame) { echo '  ', $frame['function'], ' ', count($frame['args'] ?? []), "\n"; }
        unset($error, $frame);
    }
    echo "after $name\n";
}
try {
    usort($list, function (string $a, array $b) { return 0; });
} catch (TypeError $error) {
    echo preg_replace('~called in .*~', '', $error->getMessage()), ' ', count($error->getTrace()), "\n";
}
echo json_encode($list), "\n";
$nested = array_map(fn($row) => array_filter($row, fn($x) => array_reduce([$x], fn($c, $i) => $c || $i > 1, false)), [[1, 2], [3]]);
echo json_encode($nested), "\n";

// A callback that cannot be entered, or takes its arguments another way:
// the built-in stays in the trace.
$list = [3, 1];
$calls = [
    'few' => fn() => array_filter($list, function ($a, $b) {}),
    'filter' => fn() => array_filter($list, function (array $a) {}),
    'map' => fn() => array_map(function (array $a) {}, $list),
    'reduce' => fn() => array_reduce($list, function ($a, array $b) {}),
    'usort' => fn() => usort($list, function (array $a, $b) {}),
    'uasort' => fn() => uasort($list, function (...$a) { throw new LogicException('stop'); }),
    'walk' => fn() => array_walk($list, function (array $a) {}),
    'walk by reference' => fn() => array_walk($list, function (&$a) { throw new LogicException('stop'); }),
    'walk recursive' => fn() => array_walk_recursive($list, function (&$a) { throw new LogicException('stop'); }),
    'any' => fn() => array_any($list, function (array $a) {}),
    'any variadic' => fn() => array_any($list, function (...$a) { throw new LogicException('stop'); }),
    'find by reference' => fn() => array_find($list, function (&$a) { throw new LogicException('stop'); }),
    'preg' => fn() => preg_replace_callback('/a/', function (int $a) {}, 'a'),
    'preg variadic' => fn() => preg_replace_callback('/a/', function (...$a) { throw new LogicException('stop'); }, 'a'),
    'udiff' => fn() => array_udiff($list, $list, function ($a, $b) { throw new LogicException('stop'); }),
    'forward' => fn() => forward_static_call(function ($a) { throw new LogicException('stop'); }, 1),
    'forward array' => fn() => forward_static_call_array(function ($a) { throw new LogicException('stop'); }, [1]),
    'call' => fn() => call_user_func(function (array $a) {}, 1),
];
foreach ($calls as $name => $call) {
    try {
        @$call();
    } catch (Throwable $error) {
        echo $name, ':';
        foreach ($error->getTrace() as $frame) {
            echo ' ', str_starts_with($frame['function'], '{') ? 'closure' : $frame['function'], '/', count($frame['args'] ?? []), '/', $frame['line'] ?? '-';
        }
        echo "\n";
    }
}
