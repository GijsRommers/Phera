--TEST--
unset() below a static property that is missing, hidden or not loaded yet
--FILE--
<?php
class A {
    public static $list = ['a' => 1, 'b' => ['c' => 2]];
    private static $hidden = [1];
    public static ?A $object = null; public $p = ['x' => 1];
    static function test(string $what, Closure $do): void { try { $do(); echo "$what: done\n"; } catch (Error $e) { echo "$what: ", $e::class, ': ', $e->getMessage(), ' line ', $e->getLine(), "\n"; } }
    static function run(): void {
        self::test('static, undeclared', function () { unset(static::$undeclared['k']); });
        self::test('self, undeclared', function () { unset(self::$undeclared['k']); });
        self::test('named, undeclared', function () { unset(A::$undeclared['k']['l']); });
        self::test('undeclared object', function () { unset(static::$undeclared->p); });
        self::test('undeclared object element', function () { unset(static::$undeclared->p['x']); });
        self::test('undeclared, dynamic', function () { $n = 'nothing'; unset(static::$$n['k']); });
        self::test('dynamic class', function () { $c = 'A'; unset($c::$undeclared['k']); });
        self::test('missing class', function () { unset(Missing::$undeclared['k']); });
        self::test('declared', function () { unset(static::$list['a'], static::$list['b']['c'], static::$list['no']['way']); echo json_encode(static::$list), "\n"; });
        self::test('object', function () { static::$object = new A; unset(static::$object->p['x']); echo json_encode(static::$object), "\n"; });
        self::test('order', function () { unset(static::$undeclared[print('key ')]); });
        self::test('read', function () { return static::$undeclared['k']; });
        self::test('write', function () { static::$undeclared['k'] = 1; });
        self::test('isset', function () { var_dump(isset(static::$undeclared['k'])); });
        self::test('reference', function () { $r = &static::$undeclared['k']; });
        self::test('increment', function () { static::$undeclared['k']++; });
        self::test('append', function () { static::$undeclared[] = 1; });
        self::test('foreach', function () { foreach ([1] as static::$undeclared['k']) {} });
        self::test('coalesce', function () { static::$undeclared['k'] ??= 1; });
    }
}
class B extends A {}
class Guarded { public private(set) static array $own = ['x' => 1]; protected static $kept = [1]; }
trait Shared { public static $list = ['a' => 1]; }
class UsesShared { use Shared; }
spl_autoload_register(function ($class) { echo "load $class\n"; if ($class === 'Late') { eval('class Late { public static $list = [1, 2]; private static $mine = [1]; public static $o; }'); } });
A::run(); B::run();
A::test('autoloaded', function () { unset(Late::$list[0]); echo json_encode(Late::$list), "\n"; });
A::test('autoloaded, private', function () { unset(Late::$mine[0]); });
A::test('null', function () { unset(Late::$o['x']); unset(Late::$o->p); });
A::test('trait', function () { unset(UsesShared::$list['a']); echo json_encode(UsesShared::$list), "\n"; });
A::test('the property itself', function () { eval('unset(A::$list);'); });
foreach (['unset(Guarded::$own["x"]);', 'unset(Guarded::$kept[0]);', 'unset(Guarded::$kept->p);'] as $code) { try { eval($code); echo "done\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; } }
(function () { try { unset(A::$hidden[0]); } catch (Error $e) { echo $e->getMessage(), "\n"; } try { unset(A::$undeclared[0]); } catch (Error $e) { echo $e->getMessage(), "\n"; } })();
--EXPECT--
static, undeclared: Error: Access to undeclared static property A::$undeclared line 8
self, undeclared: Error: Access to undeclared static property A::$undeclared line 9
named, undeclared: Error: Access to undeclared static property A::$undeclared line 10
undeclared object: Error: Access to undeclared static property A::$undeclared line 11
undeclared object element: Error: Access to undeclared static property A::$undeclared line 12
undeclared, dynamic: Error: Access to undeclared static property A::$nothing line 13
dynamic class: Error: Access to undeclared static property A::$undeclared line 14
load Missing
missing class: Error: Class "Missing" not found line 15
{"b":[]}
declared: done
{"p":[]}
object: done
key order: Error: Access to undeclared static property A::$undeclared line 18
read: Error: Access to undeclared static property A::$undeclared line 19
write: Error: Access to undeclared static property A::$undeclared line 20
bool(false)
isset: done
reference: Error: Access to undeclared static property A::$undeclared line 22
increment: Error: Access to undeclared static property A::$undeclared line 23
append: Error: Access to undeclared static property A::$undeclared line 24
foreach: Error: Access to undeclared static property A::$undeclared line 25
coalesce: Error: Access to undeclared static property A::$undeclared line 26
static, undeclared: Error: Access to undeclared static property B::$undeclared line 8
self, undeclared: Error: Access to undeclared static property A::$undeclared line 9
named, undeclared: Error: Access to undeclared static property A::$undeclared line 10
undeclared object: Error: Access to undeclared static property B::$undeclared line 11
undeclared object element: Error: Access to undeclared static property B::$undeclared line 12
undeclared, dynamic: Error: Access to undeclared static property B::$nothing line 13
dynamic class: Error: Access to undeclared static property A::$undeclared line 14
load Missing
missing class: Error: Class "Missing" not found line 15
{"b":[]}
declared: done
{"p":[]}
object: done
key order: Error: Access to undeclared static property B::$undeclared line 18
read: Error: Access to undeclared static property B::$undeclared line 19
write: Error: Access to undeclared static property B::$undeclared line 20
bool(false)
isset: done
reference: Error: Access to undeclared static property B::$undeclared line 22
increment: Error: Access to undeclared static property B::$undeclared line 23
append: Error: Access to undeclared static property B::$undeclared line 24
foreach: Error: Access to undeclared static property B::$undeclared line 25
coalesce: Error: Access to undeclared static property B::$undeclared line 26
load Late
{"1":2}
autoloaded: done
autoloaded, private: Error: Cannot access private property Late::$mine line 36
null: done
[]
trait: done
the property itself: Error: Attempt to unset static property A::$list line 1
Cannot indirectly modify private(set) property Guarded::$own from global scope
Cannot access protected property Guarded::$kept
Cannot access protected property Guarded::$kept
Cannot access private property A::$hidden
Access to undeclared static property A::$undeclared
