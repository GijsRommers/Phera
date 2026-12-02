<?php
declare(strict_types=1);
namespace App;
set_error_handler(function ($no, $str) {
    $frame = debug_backtrace()[1] ?? [];
    $args = array_map(fn ($v) => is_object($v) ? get_class($v) : var_export($v, true), $frame['args'] ?? []);
    echo "handler: $str | ", ($frame['function'] ?? '-'), '(', implode(', ', $args), ")\n";
    return true;
});
class Name { function __toString(): string { return 'named'; } }
function exact() {
    return [strlen('abc'), str_repeat('ab', 2), round(2.5), abs(-3), intdiv(7, 2), substr('hello', 1, 3),
        array_key_exists('a', ['a' => 1]), max([1, 5, 3]), implode(',', [1, 2]), in_array('x', ['x']), is_numeric('12'), strtolower('AB'), str_pad('x', 3, '-'), count([1, 2]), sprintf('%05.1f', 3.14159)];
}
function coerced() {
    $out = [];
    $calls = [fn () => strlen(123), fn () => str_repeat('ab', '2'), fn () => round('2.5'), fn () => abs('-3'), fn () => intdiv('7', 2.0),
        fn () => substr(12345, 1, '3'), fn () => strtolower(new Name), fn () => str_pad(5, 3, 0), fn () => sprintf('%d', '12abc'),
        fn () => strlen(null), fn () => str_repeat('x', 2.0), fn () => round(true), fn () => round(2), fn () => str_contains('abc', 'b')];
    foreach ($calls as $f) {
        try { $out[] = $f(); } catch (\TypeError $e) { $out[] = $e->getMessage(); }
    }
    return $out;
}
function invalid() {
    $out = [];
    foreach ([fn () => strlen([]), fn () => str_repeat('a', 'b'), fn () => intdiv('x', 1), fn () => substr('abc', 1.5), fn () => strtolower(new \stdClass)] as $f) {
        try { $out[] = var_export($f(), true); } catch (\TypeError $e) { $out[] = get_class($e) . ': ' . $e->getMessage(); }
    }
    return $out;
}
function callables() {
    $out = [];
    $out[] = implode(',', array_map('strtoupper', ['a', 'b']));
    $out[] = implode(',', array_map(fn ($x) => $x * 2, [1, 2]));
    $out[] = implode(',', array_filter([1, 0, 2], null));
    $sorted = [3, 1, 2]; usort($sorted, fn ($a, $b) => $a <=> $b); $out[] = implode(',', $sorted);
    try { array_map('no_such_function', [1]); } catch (\TypeError $e) { $out[] = $e->getMessage(); }
    try { usort($sorted, 'Nope::cmp'); } catch (\TypeError $e) { $out[] = $e->getMessage(); }
    $out[] = var_export(is_callable('strlen'), true);
    $out[] = call_user_func('str_repeat', 'z', 3);
    $out[] = call_user_func_array('sprintf', ['%s=%s', 'k', 'v']);
    return $out;
}
for ($i = 0; $i < 2; $i++) {
    echo json_encode(exact()), "\n";
    echo json_encode(coerced()), "\n";
    echo json_encode(invalid()), "\n";
    echo json_encode(callables()), "\n";
}
