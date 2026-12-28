--TEST--
Constant array unpacking rejects non-arrays without changing ordinary unpacking
--FILE--
<?php
const BAD = 42;
class BadClass { const X = [...BAD]; }
class BadObject { public array $x = [...BAD]; }
class BadStatic { public static $x = [...BAD]; }
class Policy {
    const BAD = 42;
    public static function defaults($x = [...self::BAD]) { return $x; }
    public static function local() { static $x = [...self::LATER]; return $x; }
    public static function body() { return [...self::LATER]; }
    const LATER = 42;
}
function badParam($first = 1, $x = [...BAD]) { return $x; }
function badLocal() { static $x = [...BAD]; return $x; }
function badObjectParam($x = [...new ArrayIterator([1])]) { return $x; }
function ordinary($x = []) { return [...new ArrayIterator([1])]; }
function check($name, $call) {
    try { echo json_encode($call()), "\n"; }
    catch (Throwable $e) { echo $name, ' ', get_class($e), ': ', $e->getMessage(), "\n"; }
}
check('constant', fn() => BadClass::X);
check('retry', fn() => BadClass::X);
check('instance', fn() => new BadObject);
check('static', fn() => BadStatic::$x);
check('parameter', fn() => badParam());
check('self parameter', fn() => Policy::defaults());
check('self provided', fn() => Policy::defaults(['provided']));
check('later local', fn() => Policy::local());
check('later body', fn() => Policy::body());
check('provided', fn() => badParam(1, ['ok']));
check('object parameter', fn() => badObjectParam());
check('static local', fn() => badLocal());
check('runtime', fn() => [...BAD]);
check('object', fn() => [...new stdClass]);
check('iterator', fn() => ordinary());
--EXPECT--
constant Error: Only arrays can be unpacked in constant expression
retry Error: Only arrays can be unpacked in constant expression
instance Error: Only arrays can be unpacked in constant expression
static Error: Only arrays can be unpacked in constant expression
parameter Error: Only arrays can be unpacked in constant expression
self parameter Error: Only arrays can be unpacked in constant expression
["provided"]
later local Error: Only arrays and Traversables can be unpacked, int given
later body Error: Only arrays and Traversables can be unpacked, int given
["ok"]
object parameter Error: Only arrays can be unpacked in constant expression
static local Error: Only arrays and Traversables can be unpacked, int given
runtime Error: Only arrays and Traversables can be unpacked, int given
object TypeError: Only arrays and Traversables can be unpacked, stdClass given
[1]
