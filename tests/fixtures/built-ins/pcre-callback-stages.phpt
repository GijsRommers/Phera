--TEST--
PCRE callback misses validate callables and preserve count and error semantics across stages
--FILE--
<?php
$pattern = '/(?<tag>[a-z]+)/';
$subject = "a\0b";
$count = 9;
$alias =& $count;
$upper = static function ($match) use ($pattern) {
    preg_match($pattern, 'next', $nested);
    return strtoupper($match['tag']);
};
preg_match('/./u', "\xff");
$miss = preg_replace_callback('/[0-9]+/', $upper, $subject, -1, $count);
echo bin2hex($miss), ' ', $alias, ' ', preg_last_error(), "\n";
$result = preg_replace_callback($pattern, $upper, $subject, -1, $count);
echo bin2hex($result), ' ', bin2hex($subject), ' ', $alias, "\n";
$wrap = static fn($m) => '[' . $m[0] . ']';
echo preg_replace_callback(['/a/', '/b/'], $wrap, 'abab', 1, $count), ' ', $alias, "\n";
$rules = [$pattern => $upper, '/A/' => $wrap, '/B/' => static fn($m) => 'x'];
echo preg_replace_callback_array($rules, 'ab', -1, $count), ' ', $alias, "\n";
echo implode(',', preg_replace_callback_array($rules, ['a', 'ab', '12'], -1, $count)), ' ', $alias, "\n";
try {
    preg_replace_callback($pattern, static function ($m) {
        throw new Exception($m['tag']);
    }, 'fail', -1, $count);
} catch (Exception $e) {
    echo $e->getMessage(), ' ', $alias, ' ', preg_last_error(), "\n";
}
$count = 42;
preg_match('/./u', "\xff");
try {
    preg_replace_callback('/never/', 'no_such_callback', 'clean', -1, $count);
} catch (TypeError $e) {
    echo $e->getMessage(), ' ', $alias, ' ', preg_last_error(), "\n";
}
?>
--EXPECT--
610062 0 0
410042 610062 2
[a][b]ab 2
[A]x 3
[A],[A]x,12 5
fail 1 1
preg_replace_callback(): Argument #2 ($callback) must be a valid callback, function "no_such_callback" not found or invalid function name 42 4
