<?php
// The same calls written unqualified in a namespace (guarded by the global
// function), and one the namespace shadows.
namespace App {
    function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }

    function run() {
        show('preg', [preg_match('/(\d)/', 'a1', $m), $m]);
        show('str_replace', [str_replace('a', 'b', 'aa', $c), $c]);
        show('preg_match_all', [preg_match_all('/a/', 'aa', $all), $all]);
        // a call as an argument keeps the general form
        show('nested', [preg_match('/(x)/', strtolower('X'), $n), $n]);
        $stack = [1, 2, 3];
        show('pop', [array_pop($stack), $stack]);
        show('shift', [array_shift($stack), $stack]);
        $list = [3, 1, 2];
        sort($list);
        show('sort', $list);
        $last = [1, 2];
        show('end', [end($last), key($last)]);
        foreach ([1, 2] as $v) {
            $inLoop = ['x' . $v];
            array_pop($inLoop);
            show('foreach pop', $inLoop);
            preg_match('/(\d)/', "v$v", $fm);
            show('foreach preg', $fm);
        }
    }
    run();
}

namespace Shadow {
    function preg_match($pattern, $subject, &$matches) {
        $matches = ['shadowed'];
        return 42;
    }
    function run() {
        echo preg_match('/a/', 'a', $m), ' ', json_encode($m), "\n";
    }
    run();
}

// in-loop built-ins inside a namespace: the guarded forms, and a shadowing
// function
namespace Spaced {
    function strtolower($s) { return "shadow($s)"; }
    function run() {
        echo strtolower('ABC'), "\n";
        echo \strtolower('ABC'), "\n";
        echo str_repeat('ab', 2), ' ', ucfirst('x'), ' ', var_export(is_null(null), true), "\n";
        echo var_export(is_string(\strtolower('A')), true), ' ', array_last([1, 2]), "\n";
    }
    run();
}
