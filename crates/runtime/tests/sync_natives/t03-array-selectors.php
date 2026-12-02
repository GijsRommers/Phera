<?php
// `implode`, `in_array`, `array_search` and `array_unique` called through
// the general call path (an arrow function among the arguments keeps the
// direct call away), with scalars, arrays, references and `__toString()`
// objects, loose and strict, under every sort flag.
namespace App;
function show($label, $value) { echo $label, ': ', var_export($value, true), "\n"; }
class T { function __construct(public $v) {} function __toString(): string { return (string) $this->v; } }
class Boom { function __toString(): string { throw new \RuntimeException('boom'); } }

$f = fn($x) => $x;
// general path (closure in arguments) for implode / in_array / array_search / array_unique
show('implode', implode(',', array_map(fn($x) => $x, [1, 'a', null, 2.5, true, false])));
show('implode one', implode(array_map(fn($x) => $x, ['a', 'b'])));
show('implode objects', implode('-', array_map(fn($x) => $x, [new T(1), new T('x')])));
try { implode(',', array_map(fn($x) => $x, [new Boom])); } catch (\RuntimeException $e) { show('implode throws', $e->getMessage()); }
set_error_handler(function ($no, $str) { echo "handler: $str\n"; return true; });
show('implode nested', implode(',', array_map(fn($x) => $x, [[1], 'a'])));
restore_error_handler();
show('join', join('+', array_map(fn($x) => $x, [1, 2])));

$hay = array_map(fn($x) => $x, [1, '2', 'abc', null, 0, '1e1', [1]]);
foreach ([1, '1', 2, '02', 'abc', 0, null, false, '10', 10, [1], 'ABC'] as $needle) {
    show('in_array ' . var_export($needle, true), [in_array($needle, $hay), in_array($needle, $hay, true), array_search($needle, $hay), array_search($needle, $hay, true)]);
}
$objs = array_map(fn($x) => $x, [new T(1), new T('a')]);
show('in_array obj loose', in_array('a', $objs));
show('in_array obj strict', in_array($objs[1], $objs, true));
show('array_search obj loose', array_search('1', $objs));
show('array_search obj strict', array_search(new T(1), $objs, true));
try { in_array(1, array_map(fn($x) => $x, [new Boom]), true); show('strict boom', 'no call'); } catch (\Throwable $e) { show('strict boom', $e->getMessage()); }

$values = array_map(fn($x) => $x, [4, '4', '3', 4, 3, 'a', 'A', '1e1', 10, 10.0, null, '', false, true, '1']);
foreach (['default' => null, 'string' => SORT_STRING, 'regular' => SORT_REGULAR, 'numeric' => SORT_NUMERIC, 'locale' => SORT_LOCALE_STRING, 'string|case' => SORT_STRING | SORT_FLAG_CASE, 'natural' => SORT_NATURAL] as $name => $flags) {
    show("unique $name", $flags === null ? array_unique($values) : array_unique($values, $flags));
}
set_error_handler(function ($no, $str) { echo "handler: $str\n"; return true; });
show('unique arrays string', array_unique(array_map(fn($x) => $x, [[1], [2], 'Array'])));
show('unique arrays regular', array_unique(array_map(fn($x) => $x, [[1], [1], [2]]), SORT_REGULAR));
restore_error_handler();
show('unique objects', array_unique(array_map(fn($x) => $x, [new T(1), new T('1'), new T(2)])));
try { array_unique(array_map(fn($x) => $x, ['a', new Boom])); } catch (\RuntimeException $e) { show('unique throws', $e->getMessage()); }
show('unique assoc', array_unique(array_map(fn($x) => $x, ['x' => 'a', 'y' => 'b', 'z' => 'a'])));
// direct (no closure) forms
show('direct', [implode(',', [1, 2]), in_array('2', [1, 2]), array_search(2, ['a' => 1, 'b' => 2]), array_unique([1, '1', 2])]);
// references inside arrays
$r = [1, 2, 3]; foreach ($r as &$x) {} unset($x);
$withRef = [1, 2]; $y = 5; $withRef[] = &$y;
show('refs', [implode(',', $withRef), in_array(5, $withRef), array_search(5, $withRef), array_unique($withRef)]);
