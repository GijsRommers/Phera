<?php
// Warnings and deprecations under set_error_handler: the handler's trace
// has preg_replace_callback in it.
set_error_handler(function ($number, $message, $file, $line) {
    echo "handler: $message\n";
    foreach (debug_backtrace() as $frame) {
        echo '  ', $frame['function'], isset($frame['line']) ? " line {$frame['line']}" : '', "\n";
    }
    return true;
});

for ($round = 0; $round < 2; $round++) {
    echo "round $round\n";
    echo preg_replace_callback('/\d/', function ($m) {
        return $undefined . 'u';
    }, 'a1b2'), "\n";
    echo preg_replace_callback('/\d/', fn ($m) => [1], 'a1'), "\n";
    echo preg_replace_callback('/\d/', fn ($m) => NAN, 'a1'), "\n";
    var_dump(preg_replace_callback(['/a/', '/(/'], fn ($m) => 'x', 'aa'));
    var_dump(preg_replace_callback_array(['/a/' => fn ($m) => 'x', '/(/' => fn ($m) => 'y'], 'aa', -1, $count), $count);
    echo preg_replace_callback('/\d/', function ($m) {
        trigger_error("from callback $m[0]", E_USER_DEPRECATED);
        return 'd';
    }, 'a1b2'), "\n";
    echo preg_replace_callback('/\w/', function ($m) {
        static $calls = 0;
        $calls++;
        return $calls % 2 ? strlen(...)($m[0]) : $m[0] . @$nothing;
    }, 'abcd'), "\n";
}
restore_error_handler();
echo preg_replace_callback('/\d/', fn ($m) => $undefinedToo . 'w', 'a1'), "\n";
