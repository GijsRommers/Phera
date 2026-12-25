<?php
// An unqualified call in a namespace is bound when it first runs in a request.
namespace {
    function label($x) { return "global $x"; }
}
namespace App {
    class Greeter
    {
        public function __construct(public array $names = ['a', 'b']) {}
        public function first() { return label('first'); }
        public function second() { return label('second'); }
        public function native($x) { return \implode(',', [strrev($x), ucfirst($x), strlen($x), is_int($x) ? 'int' : 'other']); }
        public static function many() { $all = []; foreach ([1, 2, 3] as $i) { $all[] = label($i) . strrev("x$i"); } return \implode(' ', $all); }
    }
    function plain() { return label('plain') . count([1, 2]); }
    $greeter = new Greeter;
    \Phera\snapshot();
    $n = (int) $_GET['n'];
    $show = function () use ($greeter) {
        echo $greeter->first(), '|', $greeter->native('abc'), '|', Greeter::many(), '|', plain(), "\n";
    };
    if ($n === 0) {
        $show(); $show();
        echo $greeter->second(), "\n";
    } elseif ($n === 1) {
        if (true) {
            function label($x) { return "mine $x"; }
            function strrev($x) { return "reversed"; }
            function strlen($x) { return "length"; }
            function is_int($x) { return true; }
            function count($x) { return "counted"; }
        }
        $show(); $show();
        echo $greeter->second(), "\n";
    } elseif ($n === 2) {
        $show();
        eval('namespace App; function label($x) { return "late $x"; } function strrev($x) { return "late"; } function is_int($x) { return true; }');
        $show();                              // bound already: still the global ones
        echo $greeter->second(), "\n";        // a site that had not run
    } else {
        $greeter->names[] = 'c';
        eval('namespace App; function ucfirst($x) { return "only this"; }');
        $show();
        echo $greeter->second(), \implode($greeter->names), "\n";
    }
}
