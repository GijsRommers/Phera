<?php
// Native calls from the interpreter loop and native code calling back into
// PHP: synchronous natives, callbacks that are native functions, exceptions,
// destructors, autoloading and warnings inside re-entered code.

spl_autoload_register(function (string $class) {
    echo "autoload $class\n";
    if ($class === 'Lazy') {
        eval('final class Lazy { public static function twice(int $n): int { return 2 * $n; } }');
    }
});

final class Noisy {
    public function __construct(private string $name) {}
    public function __destruct() { echo "destruct {$this->name}\n"; }
}

final class Name { public function __toString(): string { return 'name'; } }

final class Row implements JsonSerializable {
    public function __construct(private int $id) {}
    public function jsonSerialize(): mixed { return ['id' => $this->id]; }
}

final class Hooked {
    public int $seen = 0;
    public string $label { get => 'label-' . ++$this->seen; }
}

function numbers() { yield 1; yield 2; yield 3; }

// Native functions as callbacks.
echo implode(',', array_map('trim', [' a', 'b ', ' c '])), "\n";
$upper = Closure::fromCallable('strtoupper');
echo $upper('abc'), "\n";
echo call_user_func('str_repeat', 'ab', 2), "\n";
echo implode(',', array_map('intdiv', [7, 9], [2, 4])), "\n";
var_dump(array_map('strlen', ['', 'x', 'xy']));

// A callable that names a class runs the autoloader first.
echo implode(',', array_map('Lazy::twice', [1, 2, 3])), "\n";

// Native code calls PHP, which calls native functions and throws.
$sum = 0;
$words = ['alpha', 'beta'];
array_walk($words, function ($word) use (&$sum) {
    $sum += strlen(strtoupper($word));
});
echo $sum, "\n";
try {
    array_walk($words, function ($word) {
        if ($word === 'beta') {
            throw new RuntimeException("no $word");
        }
    });
} catch (RuntimeException $error) {
    echo get_class($error), ': ', $error->getMessage(), "\n";
}
try {
    usort($words, fn ($a, $b) => throw new LogicException('in usort'));
} catch (LogicException $error) {
    echo $error->getMessage(), "\n";
}

// Destructors run when the callback's variables go.
array_walk($words, function ($word) {
    $noisy = new Noisy($word);
    echo "callback $word\n";
});
echo "after walk\n";

// String conversions and objects in native arguments.
echo str_repeat(new Name(), 2), "\n";
echo json_encode([new Row(7), new Row(8)]), "\n";
$hooked = new Hooked();
echo json_encode($hooked), "\n";
var_dump(get_object_vars($hooked));
echo count(iterator_to_array(numbers())), "\n";

// Warnings from native functions, inside and outside callbacks, with a
// handler installed.
set_error_handler(function (int $level, string $message) {
    echo "handler: $message\n";
    return true;
});
echo intdiv(7, 2), str_repeat('-', 3), "\n";
var_dump(array_map(fn ($value) => array_key_exists('x', $value), [[], ['x' => 1]]));
var_dump(hex2bin('abc'));
try {
    strpos('abc', 'c', 10);
} catch (ValueError $error) {
    echo $error->getMessage(), ' at ', $error->getTrace()[0]['function'], "\n";
}
array_walk($words, fn ($word) => hex2bin('abc'));
restore_error_handler();

// PCRE settings read on every call, changed with ini_set.
var_dump(preg_match('/(\d+)+y/', 'x' . str_repeat('1', 12) . 'x y'));
echo preg_last_error_msg(), "\n";
ini_set('pcre.jit', '0');
ini_set('pcre.backtrack_limit', '10');
var_dump(preg_match('/(\d+)+y/', 'x' . str_repeat('1', 12) . 'x y'));
echo preg_last_error_msg(), "\n";
ini_restore('pcre.backtrack_limit');
ini_restore('pcre.jit');
var_dump(preg_match('/(\d+)+y/', 'x' . str_repeat('1', 12) . 'x y'));
echo preg_last_error_msg(), "\n";
var_dump(preg_match('/a(b)?c/', 'xac', $matches), $matches);
echo preg_replace_callback('/\d/', fn ($m) => $m[0] * 2, 'a1b2c3'), "\n";

// A generator that calls native code that calls back.
function mapped(array $values) {
    foreach ($values as $value) {
        yield array_sum(array_map(fn ($n) => $n * $value, [1, 2]));
    }
}
echo implode(',', iterator_to_array(mapped([1, 2, 3]))), "\n";
echo "done\n";
