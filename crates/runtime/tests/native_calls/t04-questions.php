<?php
// Questions about classes, callables and the running call that load no
// class, next to the same questions where one has to be loaded first.
interface Shape {}
interface Round extends Shape {}
abstract class Base implements Shape { public function __call($n, $a) {} private function hidden() {} }
class Circle extends Base implements Round { public function __invoke() {} public static function make() {} protected function area() {} }
class Plain {}
trait Helper {}
enum Suit: string { case A = 'a'; }

spl_autoload_register(function ($name) {
    echo "[load ", ctype_print($name) ? $name : bin2hex($name), "]";
    if ($name === 'Late') { eval('class Late extends Circle {}'); }
});

function ask(mixed $value, string $target): array
{
    return [
        is_a($value, $target), is_a($value, $target, true), is_a($value, $target, false),
        is_subclass_of($value, $target), is_subclass_of($value, $target, false),
    ];
}
$values = [new Circle, new Plain, Suit::A, 'Circle', 'circle', '\Circle', 'Plain', 'Shape', 'Helper', 'Missing', '', 5, null];
foreach ($values as $value) {
    foreach (['Shape', 'Base', 'circle', '\Base', 'Circle', 'Nowhere', 'UnitEnum'] as $target) {
        echo json_encode(array_map(intval(...), ask($value, $target)));
    }
    echo "\n";
}
echo json_encode([is_a('Late', 'Circle', true), is_a('Late', 'Circle', true), is_subclass_of('Never', 'Circle')]), "\n";
foreach (['Circle', 'Plain', 'Round', 'Late', '\Late', 'Helper', new Circle, new Plain] as $value) {
    var_dump(get_parent_class($value));
}
foreach (['Gone', 5, null] as $value) {
    try { var_dump(get_parent_class($value)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}

function named() {}
$callables = ['strlen', 'STRLEN', '\strlen', '\\\\strlen', 'named', '\named', 'nope', '', 'compact', 'is_callable', 'func_num_args',
    'Circle::make', 'Circle::area', 'Absent::x', 'eval', "strlen\0", "\xff", 1, 1.5, true, null, [], ['Circle', 'make'], ['Circle', 'area'],
    [new Circle, 'anything'], [new Plain, 'x'], [1, 2], new Circle, new Plain, fn() => 1, strlen(...), Suit::A, STDOUT];
$answers = [];
foreach ($callables as $callable) {
    $copy = &$callable;
    $answers[] = [is_callable($callable), is_callable($callable, true), \is_callable(value: $callable)];
    unset($copy);
}
echo json_encode($answers), "\n";
is_callable('strlen', false, $name);
echo $name, "\n";
foreach (['strlen', '\strlen', 'NAMED', 'compact', 'later', 'eval', 'Phera\x', "\xff", '', 12] as $name) {
    echo json_encode(function_exists($name));
}
if (function_exists('strlen')) { function later() { return func_num_args(); } }
echo json_encode(function_exists('later')), "\n";
try { function_exists([]); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { function_exists(); } catch (ArgumentCountError $e) { echo $e->getMessage(), "\n"; }

function counted($a = 1, &$b = null, ...$c) { return func_num_args(); }
function fixed($a, $b) { $a = func_num_args(); $b = func_get_args(); return [$a, $b]; }
class Counts {
    public $n;
    function __construct() { $this->n = func_num_args(); }
    static function make() { return func_num_args(); }
    function __call($name, $arguments) { return func_num_args(); }
}
function generated() { yield func_num_args(); yield func_num_args(); }
echo json_encode([later(), later(1, 2, 3), counted(), counted(1), counted(1, $x, 3, 4), counted(c: 1), counted(...[1, 2]), fixed(1, 2), fixed(1, 2, 3),
    (new Counts(1, 2))->n, Counts::make(1), (new Counts)->other(1, 2, 3), array_map('later', [1]), array_map(fn() => func_num_args(), [1, 2], [3, 4]),
    iterator_to_array(generated(1, 2)), (function () { return func_num_args(); })(5)]), "\n";
try { func_num_args(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { $f = 'func_num_args'; (function () use ($f) { return $f(); })(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
