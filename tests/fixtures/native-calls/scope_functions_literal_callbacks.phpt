--TEST--
Literal callbacks to scope functions are ordinary calls
--FILE--
<?php
namespace {
function t($n, $f) { try { echo $n, ': ', json_encode($f(7, 8)), "\n"; } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; } }
t('cuf args', function () { return call_user_func('func_get_args'); });
t('cuf num', function () { return call_user_func('func_num_args'); });
t('cuf arg', function () { return call_user_func('func_get_arg', 1); });
t('cuf compact', function () { $a = 1; return call_user_func('compact', 'a'); });
t('cuf extract', function () { $r = call_user_func('extract', ['zz' => 5]); return [$r, $zz ?? null]; });
t('cuf gdv', function () { $a = 1; return call_user_func('get_defined_vars'); });
t('cuf CASE', function () { $a = 1; return call_user_func('COMPACT', 'a'); });
t('cuf slash', function () { $a = 1; return call_user_func('\compact', 'a'); });
t('cuf concat', function () { $a = 1; return call_user_func('com' . 'pact', 'a'); });
t('cuf var', function () { $a = 1; $f = 'compact'; return call_user_func($f, 'a'); });
t('cuf spread', function () { $a = 1; return call_user_func('compact', ...['a']); });
t('cuf spread all', function () { $a = 1; return call_user_func(...['compact', 'a']); });
t('cufa args', function () { return call_user_func_array('func_get_args', []); });
t('cufa arg', function () { return call_user_func_array('func_get_arg', [1]); });
t('cufa compact', function () { $a = 1; return call_user_func_array('compact', ['a']); });
t('cufa extract', function () { $r = call_user_func_array('extract', [['zz' => 5]]); return [$r, $zz ?? null]; });
t('cufa gdv', function () { $a = 1; return call_user_func_array('get_defined_vars', []); });
t('cufa var', function () { $a = 1; $f = 'compact'; return call_user_func_array($f, ['a']); });
t('CUF upper', function () { $a = 1; return CALL_USER_FUNC('compact', 'a'); });
t('paren', function () { $a = 1; return ('compact')('a'); });
t('paren num', function () { return ('func_num_args')(); });
t('pipe', function () { $a = 1; return 'a' |> compact(...); });
t('pipe num', function () { return 1 |> func_get_arg(...); });
t('strict', function () { return call_user_func('func_get_arg', '1'); });
}
namespace N {
\t('ns cuf', function () { $a = 1; return call_user_func('compact', 'a'); });
\t('ns \cuf', function () { $a = 1; return \call_user_func('compact', 'a'); });
\t('ns cufa', function () { $a = 1; return \call_user_func_array('compact', ['a']); });
\t('ns direct', function () { $a = 1; return compact('a'); });
}
namespace M {
\t('paren slash', function () { $a = 1; return ('\compact')('a'); });
\t('paren fcc', function () { $a = 1; return ('compact')(...)('a'); });
\t('paren refs', function () { $r = ['q' => 1]; ('extract')($r, EXTR_REFS); $q = 9; return $r; });
\t('cuf refs', function () { $r = ['q' => 1]; \call_user_func('extract', $r, EXTR_REFS); $q = 9; return [$r, $q]; });
\t('ns pipe', function () { $a = 1; return 'a' |> compact(...); });
\t('str pipe', function () { $a = 1; return 'a' |> 'compact'; });
\t('chain pipe', function () { $a = 'x'; return 'A' |> strtolower(...) |> compact(...) |> count(...); });
\t('var pipe', function () { $a = 1; $f = 'compact'; return 'a' |> $f; });
\t('cufa str', function () { return \call_user_func_array('compact', 'a'); });
\t('cufa named', function () { $a = 1; return \call_user_func_array('compact', ['var_name' => 'a']); });
\t('cufa bad', function () { return \call_user_func_array('extract', [5]); });
\t('cuf none', function () { return \call_user_func('compact'); });
\t('cuf many', function () { return \call_user_func('get_defined_vars', 3); });
\t('cuf undefined', function () { return \call_user_func('compact', 'nope'); });
\t('nested', function () { $a = 1; return \call_user_func('count', \call_user_func('compact', 'a')); });
\t('usort', function () { $x = [1, 2]; \usort($x, 'compact'); });
function trace() { try { \call_user_func('extract', 5); } catch (\TypeError $e) { echo str_replace(__FILE__, 'FILE', $e->getTraceAsString()), "\n"; } }
trace();
function dyn() { $f = 'compact'; try { $f('a'); } catch (\Error $e) { echo str_replace(__FILE__, 'FILE', $e->getTraceAsString()), "\n"; } }
dyn();
}
namespace P {
\t('slash num', function () { return ('\func_num_args')(); });
\t('static method str', function () { return ('M\trace')(); });
\t('arrow', fn($a) => \call_user_func('func_get_args'));
\t('arrow compact', fn($a) => \call_user_func('compact', 'a')); 
$g = 5; \call_user_func('extract', ['made' => 6]); echo \json_encode([$made, \call_user_func('compact', 'g')]), "\n";
try { \call_user_func('func_num_args'); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
function gen() { $a = 1; yield \call_user_func('compact', 'a'); yield \call_user_func_array('func_get_args', []); }
foreach (gen(1, 2) as $v) echo \json_encode($v), "\n"; }
--EXPECTF--
cuf args: [7,8]
cuf num: 2
cuf arg: 8
cuf compact: {"a":1}
cuf extract: [1,5]
cuf gdv: {"a":1}
cuf CASE: {"a":1}
cuf slash: Error: Cannot call compact() dynamically
cuf concat: {"a":1}
cuf var: Error: Cannot call compact() dynamically
cuf spread: Error: Cannot call compact() dynamically
cuf spread all: Error: Cannot call compact() dynamically
cufa args: [7,8]
cufa arg: 8
cufa compact: {"a":1}
cufa extract: [1,5]
cufa gdv: {"a":1}
cufa var: Error: Cannot call compact() dynamically
CUF upper: {"a":1}
paren: {"a":1}
paren num: 2
pipe: {"a":1}
pipe num: 8
strict: 8
ns cuf: Error: Cannot call compact() dynamically
ns \cuf: {"a":1}
ns cufa: {"a":1}
ns direct: {"a":1}
paren slash: {"a":1}
paren fcc: Error: Cannot call compact() dynamically
paren refs: {"q":9}
cuf refs: [{"q":1},9]
ns pipe: {"a":1}
str pipe: {"a":1}
chain pipe: 1
var pipe: Error: Cannot call compact() dynamically
cufa str: TypeError: call_user_func_array(): Argument #2 ($args) must be of type array, string given
cufa named: {"a":1}
cufa bad: TypeError: extract(): Argument #1 ($array) must be of type array, int given
cuf none: ArgumentCountError: compact() expects at least 1 argument, 0 given
cuf many: ArgumentCountError: get_defined_vars() expects exactly 0 arguments, 1 given
cuf undefined: 
Warning: compact(): Undefined variable $nope in %s on line 49
[]
nested: 1
usort: Error: Cannot call compact() dynamically
#0 FILE(52): extract(5)
#1 FILE(53): M\trace()
#2 {main}
#0 FILE(54): compact('a')
#1 FILE(55): M\dyn()
#2 {main}
slash num: 2
static method str: #0 FILE(52): extract(5)
#1 FILE(59): M\trace()
#2 FILE(3): {closure:FILE:59}(7, 8)
#3 FILE(59): t('static method s...', Object(Closure))
#4 {main}
null
arrow: [7,8]
arrow compact: {"a":7}
[6,{"g":5}]
func_num_args() must be called from a function context
{"a":1}
[1,2]
