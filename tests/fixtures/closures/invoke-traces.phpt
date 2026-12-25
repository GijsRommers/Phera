--TEST--
Closure::__invoke has its own entry in a trace, with the arguments as they came
--FILE--
<?php
ob_start(fn($text) => preg_replace("~'(\{closure:)?/[^']*\.\.\.'~", "'$1PATH...'", str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text)));
class A { function __invoke($a) { debug_print_backtrace(); } function f($g) { return $g->__invoke($this); } static function s($x) { debug_print_backtrace(); return $x; } }
$f = function ($a = 1, &$b = null, ...$c) { $a = 'changed'; debug_print_backtrace(); foreach (debug_backtrace() as $t) echo $t['function'], '|', $t['class'] ?? '-', '|', $t['type'] ?? '-', '|', $t['line'] ?? '-', '|', isset($t['object']) ? get_class($t['object']) : '-', '|', count($t['args']), "\n"; };
$f->__invoke(1); $f->__INVOKE(1, $q, 3, 4); $f(1);
(new A)->f($f); (new A)->f(fn($x) => debug_print_backtrace());
$t = function () { throw new Exception('x'); };
try { $t->__invoke(5); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
try { (function () use ($t) { $t->__invoke(); })->__invoke('deep'); } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
array_map(fn($x) => $f->__invoke($x), [7]);
array_map([$f, '__invoke'], [8]); call_user_func([$f, '__invoke'], 9); [$f, '__invoke'](10);
(new A)->__invoke(1); A::s(...)->__invoke(2); (new A)(3);
$g = (function ($x) { yield 1; throw new Exception('gen'); }); $it = $g->__invoke(1);
try { foreach ($it as $v) echo $v; } catch (Exception $e) { echo $e->getTraceAsString(), "\n"; }
$h = function (int $x) { return $x; }; try { $h->__invoke('no'); } catch (TypeError $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
try { $h->__invoke(); } catch (Error $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
$r = function (&$x) { $x++; }; $v = 1; $r->__invoke($v); echo $v, "\n";
class D { function __construct(public $n) {} function __destruct() { echo "~$this->n "; } }
$k = function ($x) { $z = new D('local'); echo 'body '; }; $k->__invoke(new D('arg')); echo "|\n";
set_error_handler(function ($no, $m) { echo "[$m]"; debug_print_backtrace(); return true; });
$w = function ($x) { return $x . $nope; }; $w->__invoke(1); array_filter([1], function (&$x) { return $x; }); array_map(function (&$x) { return $x; }, [1]);
--EXPECT--
#0 FILE(5): {closure:FILE:4}('changed')
#1 FILE(5): Closure->__invoke(1)
{closure:FILE:4}|-|-|5|-|1
__invoke|Closure|->|5|Closure|1
#0 FILE(5): {closure:FILE:4}('changed', NULL, 3, 4)
#1 FILE(5): Closure->__invoke(1, NULL, 3, 4)
{closure:FILE:4}|-|-|5|-|4
__invoke|Closure|->|5|Closure|4
#0 FILE(5): {closure:FILE:4}('changed')
{closure:FILE:4}|-|-|5|-|1
#0 FILE(3): {closure:FILE:4}('changed')
#1 FILE(3): Closure->__invoke(Object(A))
#2 FILE(6): A->f(Object(Closure))
{closure:FILE:4}|-|-|3|-|1
__invoke|Closure|->|3|Closure|1
f|A|->|6|A|1
#0 FILE(3): {closure:FILE:6}(Object(A))
#1 FILE(3): Closure->__invoke(Object(A))
#2 FILE(6): A->f(Object(Closure))
#0 FILE(8): {closure:FILE:7}(5)
#1 FILE(8): Closure->__invoke(5)
#2 {main}
#0 FILE(9): {closure:FILE:7}()
#1 FILE(9): Closure->__invoke()
#2 FILE(9): {closure:FILE:9}('deep')
#3 FILE(9): Closure->__invoke('deep')
#4 {main}
#0 FILE(10): {closure:FILE:4}('changed')
#1 FILE(10): Closure->__invoke(7)
#2 [internal function]: {closure:FILE:10}(7)
#3 FILE(10): array_map(Object(Closure), Array)
{closure:FILE:4}|-|-|10|-|1
__invoke|Closure|->|10|Closure|1
{closure:FILE:10}|-|-|-|-|1
array_map|-|-|10|-|2
#0 [internal function]: {closure:FILE:4}('changed')
#1 [internal function]: Closure->__invoke(8)
#2 FILE(11): array_map(Array, Array)
{closure:FILE:4}|-|-|-|-|1
__invoke|Closure|->|-|Closure|1
array_map|-|-|11|-|2
#0 FILE(11): {closure:FILE:4}('changed')
#1 FILE(11): Closure->__invoke(9)
{closure:FILE:4}|-|-|11|-|1
__invoke|Closure|->|11|Closure|1
#0 FILE(11): {closure:FILE:4}('changed')
#1 FILE(11): Closure->__invoke(10)
{closure:FILE:4}|-|-|11|-|1
__invoke|Closure|->|11|Closure|1
#0 FILE(12): A->__invoke(1)
#0 FILE(12): A::s(2)
#1 FILE(12): Closure->__invoke(2)
#0 FILE(12): A->__invoke(3)
1#0 FILE(14): {closure:FILE:13}(1)
#1 {main}
{closure:FILE:15}(): Argument #1 ($x) must be of type int, string given
#0 FILE(15): {closure:FILE:15}('no')
#1 FILE(15): Closure->__invoke('no')
#2 {main}
Too few arguments to function {closure:FILE:15}(), 0 passed and exactly 1 expected
#0 FILE(16): {closure:FILE:15}()
#1 FILE(16): Closure->__invoke()
#2 {main}
2
body ~local ~arg |
[Undefined variable $nope]#0 FILE(21): {closure:FILE:20}(2, 'Undefined varia...', 'PATH...', 21)
#1 FILE(21): {closure:FILE:21}(1)
#2 FILE(21): Closure->__invoke(1)
[{closure:FILE:21}(): Argument #1 ($x) must be passed by reference, value given]#0 [internal function]: {closure:FILE:20}(2, '{closure:PATH...', 'PATH...', 21)
#1 FILE(21): array_filter(Array, Object(Closure))
[{closure:FILE:21}(): Argument #1 ($x) must be passed by reference, value given]#0 [internal function]: {closure:FILE:20}(2, '{closure:PATH...', 'PATH...', 21)
#1 FILE(21): array_map(Object(Closure), Array)
