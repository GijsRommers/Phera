<?php
// Native warnings, deprecations and TypeErrors seen by a PHP error handler, by
// debug_backtrace() inside it and by exceptions it throws. The expected output
// (native_traces.out) is PHP 8.5's, with the script's directory left out.
function show($v) {
    if (is_object($v)) return 'object(' . get_class($v) . ')';
    if (is_array($v)) return '[' . implode(', ', array_map('show', $v)) . ']';
    return var_export($v, true);
}
function frames(array $trace) {
    $out = [];
    foreach ($trace as $frame) {
        $name = ($frame['class'] ?? '') . ($frame['type'] ?? '') . $frame['function'];
        $args = array_key_exists('args', $frame) ? '(' . implode(', ', array_map('show', $frame['args'])) . ')' : '(-)';
        $out[] = $name . $args . (isset($frame['line']) ? '@' . $frame['line'] : '');
    }
    return implode(' <- ', $out);
}
set_error_handler(function ($no, $str, $file, $line) {
    echo "[$no] $str @$line\n  " . frames(array_slice(debug_backtrace(), 1)) . "\n";
    echo "  noargs: " . frames(array_slice(debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS), 1)) . "\n";
    return true;
});

// Successful calls: nothing printed.
$hits = 0;
for ($i = 0; $i < 50; $i++) {
    $hits += strlen('abc') + count([1, 2]) + (is_array([]) ? 1 : 0)
        + (in_array(2, [1, 2]) ? 1 : 0) + (array_key_exists('a', ['a' => 1]) ? 1 : 0)
        + strlen(substr('hello', 1, 2)) + strlen(str_replace('a', 'b', 'aaa'))
        + preg_match('/l+/', 'hello', $m) + (method_exists('ArrayObject', 'count') ? 1 : 0)
        + (class_exists('ArrayObject') ? 1 : 0) + strlen(get_class(new ArrayObject()))
        + strlen(json_encode(['a' => $i]));
}
echo "hits $hits\n";

// Parse-time deprecations: the frame shows the value before conversion.
strlen(null);
echo str_repeat('ab', 2.5), "\n";
echo substr('abcdef', 1, null), "\n";
echo str_pad('x', '3', '-'), "|\n";
echo strlen(str_pad(null, 2.5, '-')), "\n";
echo strtoupper(null), ucfirst(42), "|\n";

// Sensitive parameters redacted in the warning frame.
try {
    sodium_crypto_aead_chacha20poly1305_ietf_encrypt('msg', null, str_repeat('n', 12), str_repeat('k', 32));
    echo "encrypted\n";
} catch (Throwable $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}

// Body-time warnings.
var_dump(hex2bin('abc'));
var_dump(hex2bin(123));
var_dump(preg_match('/(/', 'x'));
$m = 'before';
var_dump(preg_match('/(/', 'x', $m), $m);
var_dump(@unserialize('garbage'));
var_dump(unpack('N', 'a'));
var_dump(preg_replace_callback('/(/', fn ($m) => 'y', 'x'));

// Native methods.
$object = new ArrayObject(['a' => 1]);
var_dump($object->offsetGet('missing'));
$date = new DateTime('2020-01-01');
var_dump(date_modify($date, 'garbage'));

// A warning from a nested native inside a callback.
var_dump(array_map(fn ($x) => hex2bin($x), ['a', '41']));
$items = [3, 1];
usort($items, fn ($a, $b) => strlen(str_repeat('x', 1.5)) + ($a <=> $b));
echo implode(',', $items), "\n";

// TypeErrors keep the native frame in the exception trace.
try {
    strlen([]);
} catch (TypeError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n  ", frames($e->getTrace()), "\n";
}
try {
    str_repeat('x', 'many');
} catch (TypeError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n  ", frames($e->getTrace()), "\n";
}

// A Laravel-style handler that throws ErrorException.
set_error_handler(function ($no, $str, $file, $line) {
    throw new ErrorException($str, 0, $no, $file, $line);
});
foreach (['hex2bin' => ['abc'], 'strlen' => [null], 'str_repeat' => ['ab', 1.5]] as $function => $arguments) {
    try {
        $function(...$arguments);
        echo "no exception\n";
    } catch (ErrorException $e) {
        echo 'ErrorException: ', $e->getMessage(), "\n  ", frames($e->getTrace()), "\n";
    }
}
try {
    str_pad('x', 2.5, null);
} catch (ErrorException $e) {
    echo 'ErrorException: ', $e->getMessage(), "\n  ", frames($e->getTrace()), "\n";
}
restore_error_handler();
restore_error_handler();
echo "done\n";
