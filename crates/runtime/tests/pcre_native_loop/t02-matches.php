<?php
// What the callback is given, and what the call returns and counts.
function show($m)
{
    return json_encode($m);
}

for ($round = 0; $round < 2; $round++) {
    echo "round $round\n";
    var_dump(preg_replace_callback('/\w+/', fn ($m) => 'x', 'hello world', 1, $count), $count);
    var_dump(preg_replace_callback('/\w+/', fn ($m) => 'x', 'hello world', 0, $count), $count);
    var_dump(preg_replace_callback('/(\d)(x)?/', 'show', 'a1b2x', -1, $count, PREG_OFFSET_CAPTURE), $count);
    var_dump(preg_replace_callback('/(\d)(x)?/', 'show', 'a1b2x', -1, $count, PREG_UNMATCHED_AS_NULL), $count);
    var_dump(preg_replace_callback('/(\d)(x)?/', 'show', 'a1b2x', -1, $count, PREG_UNMATCHED_AS_NULL | PREG_OFFSET_CAPTURE));
    var_dump(preg_replace_callback('/(?<d>\d)(?<x>x)?/', 'show', 'a1b2x'));
    var_dump(preg_replace_callback('/(?<d>\d)(?<x>x)?/', 'show', 'a1b2x', -1, $count, PREG_UNMATCHED_AS_NULL));
    var_dump(preg_replace_callback('/(?J)(?<n>a)|(?<n>b)/', 'show', 'ab'));
    var_dump(preg_replace_callback('/(a)(b)?(c)?/', 'show', 'a ab abc'));
    var_dump(preg_replace_callback('/z/', fn ($m) => 'q', 'abc', -1, $count), $count);
    var_dump(preg_replace_callback('/z/', fn ($m) => 'q', '', -1, $count), $count);
    var_dump(preg_replace_callback('/x*/', fn ($m) => '-', 'abc', -1, $count), $count);
    var_dump(preg_replace_callback('/é?/u', fn ($m) => '|', 'aéb'));
    var_dump(preg_replace_callback('/./u', fn ($m) => '|', "a\xff"), preg_last_error(), preg_last_error_msg());
    var_dump(preg_replace_callback('/(*MARK:A)a|(*MARK:B)b/', 'show', 'ab'));
    var_dump(preg_replace_callback('/a(?=b)\K/', fn ($m) => '|', 'abab'));
    // Arrays of patterns and of subjects.
    var_dump(preg_replace_callback(
        ['/a/', '/b/'],
        fn ($m) => strtoupper($m[0]) . 'b',
        ['k' => 'ab', 5 => 'ba', 'zz', 7],
        -1,
        $count,
    ), $count);
    var_dump(preg_replace_callback(['/a/', '/(/'], fn ($m) => 'x', ['aa', 'b'], -1, $count), $count);
    var_dump(preg_replace_callback(['p' => '/a/'], fn ($m) => 'x', 'aa'));
    var_dump(preg_replace_callback('/a/', fn ($m) => 'x', []));
    var_dump(preg_replace_callback([], fn ($m) => 'x', 'aa', -1, $count), $count);
    // preg_replace_callback_array.
    var_dump(preg_replace_callback_array(
        ['/a/' => fn ($m) => 'b', '/b/' => fn ($m) => 'c', '/c/' => 'show'],
        ['x' => 'aab', 'y' => 'q'],
        -1,
        $count,
    ), $count);
    var_dump(preg_replace_callback_array(['/\d/' => fn ($m) => $m[0] * 2], 'a1b2', 1, $count), $count);
    var_dump(preg_replace_callback_array(['/(\d)(x)?/' => 'show'], 'a1', -1, $count, PREG_OFFSET_CAPTURE));
    var_dump(preg_replace_callback_array([], 'abc', -1, $count), $count);
    var_dump(preg_replace_callback_array(['/a/' => fn ($m) => 'x', '/(/' => fn ($m) => 'y'], 'aa', -1, $count), $count);
    try {
        var_dump(preg_replace_callback_array(['/a/' => fn ($m) => 'x', 3 => fn ($m) => 'y'], 'aa'));
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
    try {
        var_dump(preg_replace_callback_array(['/a/' => fn ($m) => 'x', '/b/' => 42], 'ab'));
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
    try {
        var_dump(preg_replace_callback('/a/', 42, 'ab'));
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
    try {
        var_dump(preg_replace_callback('/a/', 'no_such_function', 'ab'));
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
    // Nested and recursive calls, the same pattern included.
    echo preg_replace_callback('/\w+/', fn ($m) => preg_replace_callback('/./', fn ($n) => strtoupper($n[0]) . '.', $m[0]), 'ab cd'), "\n";
    echo recurse('abcd ef'), "\n";
}

function recurse($subject)
{
    return preg_replace_callback('/\w+/', function ($m) {
        return strlen($m[0]) > 1 ? '(' . recurse(substr($m[0], 1)) . ')' : $m[0];
    }, $subject);
}
