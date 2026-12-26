<?php
// n <= 4
// Classes linked by a request list their methods in the order of the source,
// whatever the requests before it linked.
trait Letters { function b() {} function a() {} function d() {} function c() {} abstract function needed(); }
trait Numbers { use Letters; function two() {} function one() {} function three() {} }
class Base { function needed() {} function base() {} }
Phera\snapshot();
$n = (int) ($_GET['n'] ?? getenv('SNAPSHOT_REUSE_N'));
function show($class) {
    echo implode(' ', get_class_methods($class)), "\n";
    echo implode(' ', array_map(fn($method) => $method->name, (new ReflectionClass($class))->getMethods())), "\n";
}
if ($n & 1) {
    enum Suit { use Letters; case X; function needed() {} function own() {} }
    show('Suit');
}
if ($n & 2) {
    trait Extra { use Numbers; function y() {} function x() {} }
    class User extends Base { use Extra; function z() {} }
    show('User');
}
if ($n === 4) {
    show(new class extends Base { use Numbers, Letters { Letters::a as first; } });
}
$objects = [new class extends Base { use Numbers; function own() {} }, new class { use Letters; function needed() {} }];
array_map(show(...), $objects);
show('Numbers');
