<?php
declare(strict_types=1);
// The in-loop built-ins under strict_types: exact types answer in the
// loop, anything else is the general call's TypeError.

function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }

function strict() {
    show('repeat', str_repeat('ab', 2));
    show('lower', strtolower('AB'));
    show('is_int', is_int('1'));
    foreach ([fn () => str_repeat(5, 2), fn () => str_repeat('x', '3'), fn () => strtolower(1),
        fn () => ucfirst(null), fn () => strcasecmp('a', 1), fn () => array_last('x'),
        fn () => preg_match('/a/', 1, $m)] as $call) {
        try {
            show('call', $call());
        } catch (TypeError $e) {
            echo get_class($e), ': ', $e->getMessage(), "\n";
        }
    }
    show('preg strict', [preg_match('/(a)/', 'a', $m), $m]);
}
strict();
