<?php
// A variable passed to a by-reference parameter of a direct native call
// (`preg_match($p, $s, $m)` outside a namespace, `str_replace(..., $count)`):
// the call becomes one direct instruction that makes the reference first.

function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }

function inFunction() {
    // undefined, then defined, then a reference to another variable
    $r = preg_match('/(\d+)-(\d+)/', 'ab 12-34 cd', $m);
    show('undefined', [$r, $m]);
    $r = preg_match('/x/', 'abc', $m);
    show('existing no match', [$r, $m]);
    $target = 'before';
    $alias = &$target;
    preg_match('/(b)/', 'abc', $alias);
    show('alias', $target);
    // str_replace with $count, defined and undefined
    $s = str_replace('a', 'b', 'banana', $count);
    show('count', [$s, $count]);
    $n = 99;
    $s = str_replace(['a', 'n'], 'x', 'banana', $n);
    show('count array', [$s, $n]);
    // preg_match_all and flags
    show('all', [preg_match_all('/\d/', 'a1b2c3', $all), $all]);
    show('flags', [preg_match('/(a)(z)?/', 'a', $nul, PREG_UNMATCHED_AS_NULL), $nul]);
    // a loop: the reference is made every time, the old matches replaced
    $total = 0;
    foreach (['a1', 'b22', 'c'] as $subject) {
        if (preg_match('/\d+/', $subject, $digits)) {
            $total += (int) $digits[0];
        }
        show('loop ' . $subject, $digits);
    }
    show('total', $total);
    for ($i = 0; $i < 3; $i++) {
        preg_match('/(.)/', "x$i", $mm);
    }
    show('for', $mm);
    // non-local targets keep the general call
    $holder = ['m' => null];
    preg_match('/c/', 'abc', $holder['m']);
    show('element', $holder);
    $o = new stdClass;
    preg_match('/(a)/', 'a', $o->m);
    show('property', $o);
    // a by-value argument that is itself a reference
    $subject = 'q9';
    $subjectRef = &$subject;
    show('subject ref', [preg_match('/\d/', $subjectRef, $q), $q]);
    // the variable is being modified: the general call reports it
    $arr = [1];
    // the same variable twice
    $same = 'abc';
    show('same', [preg_match('/b/', $same, $same), $same]);
}
inFunction();

// top-level code: the variables are globals
$r = preg_match('/(o)/', 'foo', $top);
show('top', [$r, $top]);
$s = str_replace('o', '0', 'foo', $topCount);
show('top count', [$s, $topCount]);
function readsGlobal() { global $top; return $top; }
show('global', readsGlobal());

// variable variables and extract in the function: dynamic scope
function dynamic() {
    $name = 'found';
    preg_match('/(z)/', 'xyz', $$name);
    show('dynamic', $found);
    extract(['pre' => 1]);
    preg_match('/(y)/', 'xyz', $pre);
    show('extract', $pre);
}
dynamic();

// a warning from the call, through a handler, with its trace
set_error_handler(function ($no, $str) {
    echo "handler: $no $str\n";
    $trace = debug_backtrace();
    echo "frame: ", $trace[1]['function'] ?? '-', " ", json_encode($trace[1]['args'] ?? null), "\n";
    return true;
});
function warns() {
    $r = preg_match('/(unclosed/', 'abc', $w);
    show('invalid', [$r, $w]);
}
warns();
restore_error_handler();

// a type error on another argument
function typeError() {
    try {
        preg_match([], 'abc', $t);
    } catch (TypeError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    show('after type error', $t ?? 'unset');
}
typeError();

// in a closure and a method
$closure = function ($subject) {
    preg_match('/(\w)/', $subject, $c);
    return $c;
};
show('closure', $closure('hi'));
class Matcher {
    public function first(string $subject) {
        preg_match('/(\w)(\w)/', $subject, $parts);
        return $parts;
    }
}
show('method', (new Matcher)->first('ok'));
