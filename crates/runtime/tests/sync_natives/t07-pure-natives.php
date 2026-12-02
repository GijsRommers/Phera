<?php
// Built-ins the interpreter loop answers itself for exactly typed
// arguments, and the same calls with arguments that need the general call
// (conversions, deprecations, errors), in both typing modes.

function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }

function plain() {
    $values = [null, true, 0, 1.5, 'a', '', [], [1], new stdClass];
    foreach ($values as $value) {
        echo json_encode([is_null($value), is_bool($value), is_int($value), is_integer($value),
            is_long($value), is_float($value), is_double($value), is_string($value), is_array($value)]), "\n";
    }
    $ref = 'r';
    $alias = &$ref;
    show('is_string ref', is_string($alias));
    foreach (['ABC dÉf', 'abc', '', 'MiXeD 123'] as $s) {
        show("case $s", [strtolower($s), ucfirst($s), lcfirst($s), bin2hex(strrev($s)), strtoupper($s)]);
    }
    foreach ([['ab', 3], ['a', 5], ['', 9], ['xyz', 0], ['ab', 1]] as [$s, $n]) {
        show("repeat $s $n", str_repeat($s, $n));
    }
    show('repeat long', strlen(str_repeat('abc', 100000)));
    foreach ([['Hello', 'hello'], ['a', 'B'], ['abc', 'ab'], ['ab', 'abc'], ['', ''], ['Z', 'a']] as [$x, $y]) {
        show("strcasecmp $x $y", strcasecmp($x, $y));
    }
    foreach ([[], [1, 2, 3], ['x' => 'a', 'y' => 'b'], [5 => 'five']] as $array) {
        show('ends', [array_first($array), array_last($array), array_key_first($array), array_key_last($array)]);
    }
    $inner = 'inner';
    $withRef = [&$inner, 'last'];
    show('first ref', array_first($withRef));
    $withRefLast = ['first', &$inner];
    show('last ref', array_last($withRefLast));
    // conversions and errors take the general call
    show('repeat int string', str_repeat(5, 2));
    show('repeat numeric', str_repeat('x', '3'));
    try {
        str_repeat('x', -1);
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    show('strtolower int', strtolower(123));
    show('strtolower null', @strtolower(null));
    try {
        strtolower([]);
    } catch (TypeError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    try {
        array_first('nope');
    } catch (TypeError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
    show('strcasecmp float', strcasecmp(1.5, '1.5'));
}
plain();

// the same calls through a name prepared by `InitCall` (an argument that
// is itself a call)
function wrap($v) { return $v; }
function prepared() {
    show('p is_null', is_null(wrap(null)));
    show('p is_string', is_string(wrap(1)));
    show('p strtolower', strtolower(wrap('ABC')));
    show('p str_repeat', str_repeat(wrap('-'), wrap(3)));
    show('p ucfirst', ucfirst(wrap('word')));
    show('p array_last', array_last(wrap([1, 2])));
    show('p strcasecmp', strcasecmp(wrap('A'), wrap('a')));
}
prepared();
