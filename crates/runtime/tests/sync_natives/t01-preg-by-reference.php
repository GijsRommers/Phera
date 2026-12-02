<?php
// `preg_match($pattern, $subject, $matches)` and the other by-reference
// natives that run synchronously from the interpreter loop: what
// `$matches` / `$count` become, warnings and their frames, type errors.
namespace App;

function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }

// undefined $matches
$r = preg_match('/(\d+)-(\d+)/', 'ab 12-34 cd', $m);
show('undefined', [$r, $m]);
// existing $matches overwritten
$m2 = ['old'];
$r = preg_match('/x/', 'abc', $m2);
show('existing no match', [$r, $m2]);
// $matches is a reference to another variable
$target = 'before';
$ref = &$target;
preg_match('/(b)/', 'abc', $ref);
show('reference', $target);
// array element and property as $matches
$holder = ['m' => null];
preg_match('/c/', 'abc', $holder['m']);
show('element', $holder);
$o = new \stdClass;
preg_match('/(a)(b)?/', 'a', $o->m, PREG_UNMATCHED_AS_NULL);
show('property', $o);
// flags and offset
show('offset', [preg_match('/\d/', 'a1b2', $m3, PREG_OFFSET_CAPTURE, 2), $m3]);
// dynamic pattern
$p = '/' . 'b+' . '/';
show('dynamic', [preg_match($p, 'abbbc', $m4), $m4]);
// preg_match_all
show('all', [preg_match_all('/\d/', 'a1b2c3', $m5), $m5]);
// invalid pattern: warning through a handler
set_error_handler(function ($no, $str, $file, $line) {
    echo "handler: $no $str\n";
    $trace = debug_backtrace();
    echo "frames: ", count($trace), " ", $trace[1]['function'] ?? '-', " ", json_encode($trace[1]['args'] ?? null), "\n";
    return true;
});
function nested($pattern) { return preg_match($pattern, 'abc', $inner); }
show('invalid nested', nested('/[/'));
show('invalid', [preg_match('/(/', 'abc', $m6), $m6 ?? 'unset', preg_last_error(), preg_last_error_msg()]);
show('invalid dyn', [preg_match('/' . '(' . '/', 'abc', $m7), $m7]);
restore_error_handler();
// backtrack limit invalidation of a literal pattern
$subject = str_repeat('a', 30) . 'b';
show('limit before', preg_match('/(a+)+c/', $subject, $m8));
ini_set('pcre.backtrack_limit', '10');
show('limit low', [preg_match('/(a+)+c/', $subject, $m8), preg_last_error_msg(), $m8]);
ini_set('pcre.backtrack_limit', '1000000');
show('limit restored', [preg_match('/(a+)+c/', 'aac', $m8), $m8]);
// type errors
try { preg_match([], 'x', $m9); } catch (\TypeError $e) { show('type', $e->getMessage()); }
try { preg_match('/x/', 'x', $m9, 'bad'); } catch (\TypeError $e) { show('type flags', $e->getMessage()); }
show('coerced int subject', [preg_match('/1/', 123, $m10), $m10]);
// literal not passable by reference
try { eval('preg_match("/x/", "x", "lit");'); } catch (\Error $e) { show('byref literal', $e->getMessage()); }
// in a loop: same literal
$count = 0;
foreach (['a1', 'b', 'c3', 'd'] as $s) { if (preg_match('/\d/', $s, $mm)) { $count++; } }
show('loop', [$count, $mm]);
// preg_replace with count
show('replace', [preg_replace('/a/', 'b', 'banana', -1, $c), $c]);
show('replace limit', [preg_replace('/a/', 'b', 'banana', 2, $c2), $c2]);
show('replace arrays', [preg_replace(['/a/', '/n/'], ['x', 'y'], ['banana', 'k' => 'nan'], -1, $c3), $c3]);
show('replace pairwise short', preg_replace(['/a/', '/n/'], ['x'], 'banana'));
show('filter', [preg_filter('/a/', 'x', ['a', 'b', 'ca'], -1, $c4), $c4]);
show('filter str none', preg_filter('/z/', 'x', 'abc'));
try { preg_replace('/a/', ['x'], 'a'); } catch (\TypeError $e) { show('replace type', $e->getMessage()); }
set_error_handler(function ($no, $str) { echo "handler: $str\n"; return true; });
show('replace invalid', [preg_replace('/(/', 'x', 'abc', -1, $c5), $c5, preg_last_error()]);
restore_error_handler();
class S { function __toString(): string { return 'banana'; } }
show('replace stringable', [preg_replace('/a/', 'o', new S, -1, $c6), $c6]);
show('replace backref', preg_replace('/(a)(n)/', '[$2$1]', 'banana'));
show('callback', preg_replace_callback('/\d/', fn($m) => $m[0] * 2, 'a1b2', -1, $c7) . " $c7");
show('split', preg_split('/,/', 'a,b,c'));
show('grep', preg_grep('/^\d+$/', ['1', 'a', '22']));
show('str_replace count', [str_replace('a', 'o', 'banana', $c8), $c8]);

// The same calls outside the namespace (global names) and in a loop, hot.
function twice() {
    $found = [];
    for ($i = 0; $i < 3; $i++) {
        \preg_match('/(\w)(\d)/', "x$i", $found[$i]);
        \preg_match_all('/\d/', "1$i", $all);
        $found[] = \preg_replace('/\d/', '#', "a$i", 1, $count) . $count;
    }
    return [$found, $all];
}
show('hot', twice());
