--TEST--
Scope functions reject dynamic calls
--FILE--
<?php
function t($n, $f) { try { echo $n, ': '; var_dump($f()); } catch (\Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; } }
t('compact var', function () { $a = 1; $f = 'compact'; return $f('a'); });
t('extract var', function () { $f = 'extract'; $r = $f(['zz' => 5]); return [$r, $zz ?? null]; });
t('extract ref', function () { $arr = ['q' => 1]; $f = 'extract'; $f($arr, EXTR_REFS); return $arr; });
t('gdv', function () { $a = 1; $f = 'get_defined_vars'; return $f(); });
t('fna', function () { $f = 'func_num_args'; return $f(); });
t('fga cuf', function () { return call_user_func('func_get_args'); });
t('fg arg', function () { return call_user_func_array('func_get_arg', [0]); });
t('fcc', function () { $a = 1; $f = compact(...); return $f('a'); });
t('refl', function () { $a = 1; return (new ReflectionFunction('compact'))->invoke('a'); });
t('array_map', function () { $a = 1; return array_map('compact', ['a']); });
t('badargs', function () { $f = 'extract'; return $f(); });
t('fromCallable', function () { $a=1; return Closure::fromCallable('compact')('a'); });
--EXPECT--
compact var: Error: Cannot call compact() dynamically
extract var: Error: Cannot call extract() dynamically
extract ref: Error: Cannot call extract() dynamically
gdv: Error: Cannot call get_defined_vars() dynamically
fna: Error: Cannot call func_num_args() dynamically
fga cuf: array(0) {
}
fg arg: ValueError: func_get_arg(): Argument #1 ($position) must be less than the number of the arguments passed to the currently executed function
fcc: Error: Cannot call compact() dynamically
refl: Error: Cannot call compact() dynamically
array_map: Error: Cannot call compact() dynamically
badargs: ArgumentCountError: extract() expects at least 1 argument, 0 given
fromCallable: Error: Cannot call compact() dynamically
