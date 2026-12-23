--TEST--
A built-in function that calls a callback has its own frame in a trace
--FILE--
<?php
// PHP runs the callback inside the built-in, so its trace names both.
function show($a = 0, $b = 0) {
    echo preg_replace('~/\S*?\.php~', 'here', (new Exception)->getTraceAsString()), "\n--\n";
    return 0;
}
class C {
    static function st($a = 0) { return show($a); }
    function m($a = 0) { return show($a); }
    function forward() { return forward_static_call([self::class, 'st'], 5); }
    function forward_array() { return forward_static_call_array('C::st', [5]); }
}
$c = new C;
$list = [2, 1];
$nested = [[1]];
array_walk($list, 'show');
array_walk_recursive($nested, 'show');
array_find([1], 'show');
array_find_key([1], 'show');
array_any([1], 'show');
array_all([1], [$c, 'm']);
array_udiff([1], [2], 'show');
array_uintersect([1], [2], 'show');
array_diff_ukey([1], [2], 'show');
array_udiff_uassoc([1], [2], 'show', 'show');
usort($list, 'show');
array_map([$c, 'm'], [1]);
preg_replace_callback('/a/', 'show', 'a');
(new ReflectionFunction('show'))->invoke(1, 2);
(new ReflectionFunction('show'))->invokeArgs([1, 2]);
(new ReflectionMethod($c, 'm'))->invoke($c, 3);
(new ReflectionMethod('C', 'st'))->invokeArgs(null, [3]);
$c->forward();
$c->forward_array();
try {
    array_walk($list, function () { throw new Exception('walk'); });
} catch (Exception $e) {
    echo preg_replace('~/\S*?\.php~', 'here', $e->getTraceAsString()), "\n";
}
show();
?>
--EXPECT--
#0 [internal function]: show(2, 0)
#1 here(16): array_walk(Array, 'show')
#2 {main}
--
#0 [internal function]: show(1, 1)
#1 here(16): array_walk(Array, 'show')
#2 {main}
--
#0 [internal function]: show(1, 0)
#1 here(17): array_walk_recursive(Array, 'show')
#2 {main}
--
#0 [internal function]: show(1, 0)
#1 here(18): array_find(Array, 'show')
#2 {main}
--
#0 [internal function]: show(1, 0)
#1 here(19): array_find_key(Array, 'show')
#2 {main}
--
#0 [internal function]: show(1, 0)
#1 here(20): array_any(Array, 'show')
#2 {main}
--
#0 here(9): show(1)
#1 [internal function]: C->m(1, 0)
#2 here(21): array_all(Array, Array)
#3 {main}
--
#0 [internal function]: show(1, 2)
#1 here(22): array_udiff(Array, Array, 'show')
#2 {main}
--
#0 [internal function]: show(1, 2)
#1 here(23): array_uintersect(Array, Array, 'show')
#2 {main}
--
#0 [internal function]: show(0, 0)
#1 here(24): array_diff_ukey(Array, Array, 'show')
#2 {main}
--
#0 [internal function]: show(0, 0)
#1 here(25): array_udiff_uassoc(Array, Array, 'show', 'show')
#2 {main}
--
#0 [internal function]: show(1, 2)
#1 here(25): array_udiff_uassoc(Array, Array, 'show', 'show')
#2 {main}
--
#0 [internal function]: show(2, 1)
#1 here(26): usort(Array, 'show')
#2 {main}
--
#0 here(9): show(1)
#1 [internal function]: C->m(1)
#2 here(27): array_map(Array, Array)
#3 {main}
--
#0 [internal function]: show(Array)
#1 here(28): preg_replace_callback('/a/', 'show', 'a')
#2 {main}
--
#0 [internal function]: show(1, 2)
#1 here(29): ReflectionFunction->invoke(1, 2)
#2 {main}
--
#0 [internal function]: show(1, 2)
#1 here(30): ReflectionFunction->invokeArgs(Array)
#2 {main}
--
#0 here(9): show(3)
#1 [internal function]: C->m(3)
#2 here(31): ReflectionMethod->invoke(Object(C), 3)
#3 {main}
--
#0 here(8): show(3)
#1 [internal function]: C::st(3)
#2 here(32): ReflectionMethod->invokeArgs(NULL, Array)
#3 {main}
--
#0 here(8): show(5)
#1 [internal function]: C::st(5)
#2 here(10): forward_static_call(Array, 5)
#3 here(33): C->forward()
#4 {main}
--
#0 here(8): show(5)
#1 [internal function]: C::st(5)
#2 here(11): forward_static_call_array('C::st', Array)
#3 here(34): C->forward_array()
#4 {main}
--
#0 [internal function]: {closure:here:36}(2, 0)
#1 here(36): array_walk(Array, Object(Closure))
#2 {main}
#0 here(40): show()
#1 {main}
--
