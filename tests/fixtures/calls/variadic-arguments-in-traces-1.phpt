--TEST--
Variadic and surplus arguments in backtraces
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function t(){debug_print_backtrace();}
function f(...$a){$a=[];t();}
function g($x,...$a){$x=8;$a[]=1;t();}
function s($x){t();}
f(1,"two",[3]);
f();
g(1,2,3);
g(1);
s(1,2,3);
class K{function m(...$a){t();}static function st(...$a){t();}}
(new K)->m(1,2);
K::st(3);
--EXPECT--
#0 FILE(4): t()
#1 FILE(7): f(1, 'two', Array)
#0 FILE(4): t()
#1 FILE(8): f()
#0 FILE(5): t()
#1 FILE(9): g(8, 2, 3)
#0 FILE(5): t()
#1 FILE(10): g(8)
#0 FILE(6): t()
#1 FILE(11): s(1, 2, 3)
#0 FILE(12): t()
#1 FILE(13): K->m(1, 2)
#0 FILE(12): t()
#1 FILE(14): K::st(3)
