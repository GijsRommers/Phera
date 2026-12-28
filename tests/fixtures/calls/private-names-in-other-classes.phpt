--TEST--
A caller's private method is only called on objects of classes that extend it
--FILE--
<?php
// A caller's own private method is meant only for objects of its class and
// of classes that extend it. Every loop runs a site more than once, with
// receivers of several classes in turn.
interface Finder { public function find($id); }
trait Finds { private function find($id) { return 'trait:' . $id; } private static function make($id) { return static::class . ":$id"; } }
class Catalogue implements Finder {
    public function find($id) { return 'catalogue:' . $id . ':' . static::class; }
    public static function make($id) { return 'made:' . $id . ':' . static::class; }
    protected function guarded() { return 'catalogue guarded'; }
}
class Fallback extends Catalogue { public function find($id) { return 'fallback>' . parent::find($id); } }
class Magic { public function __call($name, $arguments) { return "__call $name " . implode(',', $arguments); }
    public static function __callStatic($name, $arguments) { return "__callStatic $name"; } }
class Base {
    private function find($id) { return 'base:' . $id . ':' . static::class; }
    private function guarded() { return 'base guarded'; }
    private function offsetGet($key) { return 'base offset'; }
    private function format($format) { return 'base format'; }
    public function ask($other, $id) { return $other->find($id); }
    public function mine($id) { return $this->find($id); }
    public function byName($other, $name, $id) { return $other->$name($id); }
    public function guard($other) { return $other->guarded(); }
    public function native($other) { return $other->offsetGet(0); }
    public function date($other) { return $other->format('Y'); }
    public function callable($other) { return ($other->find(...))('first-class'); }
    public function bound($other) { return (fn($id) => $other->find($id))('closure'); }
    public static function askStatic($other, $id) { return $other->find($id); }
}
class Child extends Base { public function find($id) { return 'child:' . $id; } public function guarded() { return 'child guarded'; } }
class GrandChild extends Child { private function ask2() {} }
class UsesTrait { use Finds;
    public function ask($other, $id) { return $other->find($id); }
    public static function named($id) { return [Catalogue::make($id), Fallback::make($id), self::make($id), static::make($id)]; } }
class ExtendsTrait extends UsesTrait { public function find($id) { return 'extends:' . $id; } public static function make($id) { return 'own:' . $id; } }

function show(callable $call): void {
    try { echo json_encode($call()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
$receivers = [new Catalogue, new Fallback, new Base, new Child, new GrandChild, new Magic, new UsesTrait, new ExtendsTrait, new stdClass];
$callers = [new Base, new Child, new GrandChild, new UsesTrait, new ExtendsTrait];
for ($round = 0; $round < 3; $round++) {
    foreach ($callers as $caller) {
        foreach ($receivers as $receiver) {
            show(fn() => $caller->ask($receiver, $round));
            if ($caller instanceof Base) {
                show(fn() => [$caller->mine($round), $caller->byName($receiver, 'find', $round)]);
                if ($receiver instanceof Finder) show(fn() => $caller->byName($receiver, 'FIND', $round));
                show(fn() => $caller->guard($receiver));
                show(fn() => $caller->callable($receiver));
                show(fn() => $caller->bound($receiver));
                show(fn() => $caller::askStatic($receiver, $round));
            }
        }
    }
    show(fn() => (new Base)->native(new ArrayObject(['element'])));
    show(fn() => (new Base)->native(new class extends ArrayObject { public function offsetGet($key): mixed { return 'overridden'; } }));
    show(fn() => (new Base)->date(new DateTimeImmutable('2025-01-01')));
    show(fn() => UsesTrait::named($round));
    show(fn() => ExtendsTrait::named($round));
}
// A closure bound to another scope sees that scope's private methods.
$ask = fn($other) => $other->find('bound');
foreach ([Base::class, Child::class, Catalogue::class, null, Base::class] as $scope) {
    $bound = $scope === null ? $ask : Closure::bind($ask, null, $scope);
    foreach ($receivers as $receiver) show(fn() => $bound($receiver));
}
?>
--EXPECT--
"catalogue:0:Catalogue"
["base:0:Base","catalogue:0:Catalogue"]
"catalogue:0:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:0:Catalogue"
"fallback>catalogue:0:Fallback"
["base:0:Base","fallback>catalogue:0:Fallback"]
"fallback>catalogue:0:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:0:Fallback"
"base:0:Base"
["base:0:Base","base:0:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:0:Base"
"base:0:Child"
["base:0:Base","base:0:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:0:Child"
"base:0:GrandChild"
["base:0:Base","base:0:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:0:GrandChild"
"__call find 0"
["base:0:Base","__call find 0"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 0"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:0"
["base:0:Base","extends:0"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:0"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:0:Catalogue"
["base:0:Child","catalogue:0:Catalogue"]
"catalogue:0:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:0:Catalogue"
"fallback>catalogue:0:Fallback"
["base:0:Child","fallback>catalogue:0:Fallback"]
"fallback>catalogue:0:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:0:Fallback"
"base:0:Base"
["base:0:Child","base:0:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:0:Base"
"base:0:Child"
["base:0:Child","base:0:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:0:Child"
"base:0:GrandChild"
["base:0:Child","base:0:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:0:GrandChild"
"__call find 0"
["base:0:Child","__call find 0"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 0"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:0"
["base:0:Child","extends:0"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:0"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:0:Catalogue"
["base:0:GrandChild","catalogue:0:Catalogue"]
"catalogue:0:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:0:Catalogue"
"fallback>catalogue:0:Fallback"
["base:0:GrandChild","fallback>catalogue:0:Fallback"]
"fallback>catalogue:0:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:0:Fallback"
"base:0:Base"
["base:0:GrandChild","base:0:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:0:Base"
"base:0:Child"
["base:0:GrandChild","base:0:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:0:Child"
"base:0:GrandChild"
["base:0:GrandChild","base:0:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:0:GrandChild"
"__call find 0"
["base:0:GrandChild","__call find 0"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 0"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:0"
["base:0:GrandChild","extends:0"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:0"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:0:Catalogue"
"fallback>catalogue:0:Fallback"
Error: Call to private method Base::find() from scope UsesTrait
"child:0"
"child:0"
"__call find 0"
"trait:0"
"trait:0"
Error: Call to undefined method stdClass::find()
"catalogue:0:Catalogue"
"fallback>catalogue:0:Fallback"
Error: Call to private method Base::find() from scope UsesTrait
"child:0"
"child:0"
"__call find 0"
"trait:0"
"trait:0"
Error: Call to undefined method stdClass::find()
"element"
"overridden"
"2025"
["made:0:Catalogue","made:0:Fallback","UsesTrait:0","UsesTrait:0"]
["made:0:Catalogue","made:0:Fallback","ExtendsTrait:0","own:0"]
"catalogue:1:Catalogue"
["base:1:Base","catalogue:1:Catalogue"]
"catalogue:1:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:1:Catalogue"
"fallback>catalogue:1:Fallback"
["base:1:Base","fallback>catalogue:1:Fallback"]
"fallback>catalogue:1:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:1:Fallback"
"base:1:Base"
["base:1:Base","base:1:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:1:Base"
"base:1:Child"
["base:1:Base","base:1:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:1:Child"
"base:1:GrandChild"
["base:1:Base","base:1:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:1:GrandChild"
"__call find 1"
["base:1:Base","__call find 1"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 1"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:1"
["base:1:Base","extends:1"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:1"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:1:Catalogue"
["base:1:Child","catalogue:1:Catalogue"]
"catalogue:1:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:1:Catalogue"
"fallback>catalogue:1:Fallback"
["base:1:Child","fallback>catalogue:1:Fallback"]
"fallback>catalogue:1:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:1:Fallback"
"base:1:Base"
["base:1:Child","base:1:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:1:Base"
"base:1:Child"
["base:1:Child","base:1:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:1:Child"
"base:1:GrandChild"
["base:1:Child","base:1:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:1:GrandChild"
"__call find 1"
["base:1:Child","__call find 1"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 1"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:1"
["base:1:Child","extends:1"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:1"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:1:Catalogue"
["base:1:GrandChild","catalogue:1:Catalogue"]
"catalogue:1:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:1:Catalogue"
"fallback>catalogue:1:Fallback"
["base:1:GrandChild","fallback>catalogue:1:Fallback"]
"fallback>catalogue:1:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:1:Fallback"
"base:1:Base"
["base:1:GrandChild","base:1:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:1:Base"
"base:1:Child"
["base:1:GrandChild","base:1:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:1:Child"
"base:1:GrandChild"
["base:1:GrandChild","base:1:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:1:GrandChild"
"__call find 1"
["base:1:GrandChild","__call find 1"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 1"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:1"
["base:1:GrandChild","extends:1"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:1"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:1:Catalogue"
"fallback>catalogue:1:Fallback"
Error: Call to private method Base::find() from scope UsesTrait
"child:1"
"child:1"
"__call find 1"
"trait:1"
"trait:1"
Error: Call to undefined method stdClass::find()
"catalogue:1:Catalogue"
"fallback>catalogue:1:Fallback"
Error: Call to private method Base::find() from scope UsesTrait
"child:1"
"child:1"
"__call find 1"
"trait:1"
"trait:1"
Error: Call to undefined method stdClass::find()
"element"
"overridden"
"2025"
["made:1:Catalogue","made:1:Fallback","UsesTrait:1","UsesTrait:1"]
["made:1:Catalogue","made:1:Fallback","ExtendsTrait:1","own:1"]
"catalogue:2:Catalogue"
["base:2:Base","catalogue:2:Catalogue"]
"catalogue:2:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:2:Catalogue"
"fallback>catalogue:2:Fallback"
["base:2:Base","fallback>catalogue:2:Fallback"]
"fallback>catalogue:2:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:2:Fallback"
"base:2:Base"
["base:2:Base","base:2:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:2:Base"
"base:2:Child"
["base:2:Base","base:2:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:2:Child"
"base:2:GrandChild"
["base:2:Base","base:2:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:2:GrandChild"
"__call find 2"
["base:2:Base","__call find 2"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 2"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:2"
["base:2:Base","extends:2"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:2"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:2:Catalogue"
["base:2:Child","catalogue:2:Catalogue"]
"catalogue:2:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:2:Catalogue"
"fallback>catalogue:2:Fallback"
["base:2:Child","fallback>catalogue:2:Fallback"]
"fallback>catalogue:2:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:2:Fallback"
"base:2:Base"
["base:2:Child","base:2:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:2:Base"
"base:2:Child"
["base:2:Child","base:2:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:2:Child"
"base:2:GrandChild"
["base:2:Child","base:2:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:2:GrandChild"
"__call find 2"
["base:2:Child","__call find 2"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 2"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:2"
["base:2:Child","extends:2"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:2"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:2:Catalogue"
["base:2:GrandChild","catalogue:2:Catalogue"]
"catalogue:2:Catalogue"
Error: Call to protected method Catalogue::guarded() from scope Base
"catalogue:first-class:Catalogue"
"catalogue:closure:Catalogue"
"catalogue:2:Catalogue"
"fallback>catalogue:2:Fallback"
["base:2:GrandChild","fallback>catalogue:2:Fallback"]
"fallback>catalogue:2:Fallback"
Error: Call to protected method Catalogue::guarded() from scope Base
"fallback>catalogue:first-class:Fallback"
"fallback>catalogue:closure:Fallback"
"fallback>catalogue:2:Fallback"
"base:2:Base"
["base:2:GrandChild","base:2:Base"]
"base guarded"
"base:first-class:Base"
"base:closure:Base"
"base:2:Base"
"base:2:Child"
["base:2:GrandChild","base:2:Child"]
"base guarded"
"base:first-class:Child"
"base:closure:Child"
"base:2:Child"
"base:2:GrandChild"
["base:2:GrandChild","base:2:GrandChild"]
"base guarded"
"base:first-class:GrandChild"
"base:closure:GrandChild"
"base:2:GrandChild"
"__call find 2"
["base:2:GrandChild","__call find 2"]
"__call guarded "
"__call find first-class"
"__call find closure"
"__call find 2"
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to undefined method UsesTrait::guarded()
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
Error: Call to private method UsesTrait::find() from scope Base
"extends:2"
["base:2:GrandChild","extends:2"]
Error: Call to undefined method ExtendsTrait::guarded()
"extends:first-class"
"extends:closure"
"extends:2"
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::guarded()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
Error: Call to undefined method stdClass::find()
"catalogue:2:Catalogue"
"fallback>catalogue:2:Fallback"
Error: Call to private method Base::find() from scope UsesTrait
"child:2"
"child:2"
"__call find 2"
"trait:2"
"trait:2"
Error: Call to undefined method stdClass::find()
"catalogue:2:Catalogue"
"fallback>catalogue:2:Fallback"
Error: Call to private method Base::find() from scope UsesTrait
"child:2"
"child:2"
"__call find 2"
"trait:2"
"trait:2"
Error: Call to undefined method stdClass::find()
"element"
"overridden"
"2025"
["made:2:Catalogue","made:2:Fallback","UsesTrait:2","UsesTrait:2"]
["made:2:Catalogue","made:2:Fallback","ExtendsTrait:2","own:2"]
"catalogue:bound:Catalogue"
"fallback>catalogue:bound:Fallback"
"base:bound:Base"
"base:bound:Child"
"base:bound:GrandChild"
"__call find bound"
Error: Call to private method UsesTrait::find() from scope Base
"extends:bound"
Error: Call to undefined method stdClass::find()
"catalogue:bound:Catalogue"
"fallback>catalogue:bound:Fallback"
Error: Call to private method Base::find() from scope Child
"child:bound"
"child:bound"
"__call find bound"
Error: Call to private method UsesTrait::find() from scope Child
"extends:bound"
Error: Call to undefined method stdClass::find()
"catalogue:bound:Catalogue"
"fallback>catalogue:bound:Fallback"
Error: Call to private method Base::find() from scope Catalogue
"child:bound"
"child:bound"
"__call find bound"
Error: Call to private method UsesTrait::find() from scope Catalogue
"extends:bound"
Error: Call to undefined method stdClass::find()
"catalogue:bound:Catalogue"
"fallback>catalogue:bound:Fallback"
Error: Call to private method Base::find() from global scope
"child:bound"
"child:bound"
"__call find bound"
Error: Call to private method UsesTrait::find() from global scope
"extends:bound"
Error: Call to undefined method stdClass::find()
"catalogue:bound:Catalogue"
"fallback>catalogue:bound:Fallback"
"base:bound:Base"
"base:bound:Child"
"base:bound:GrandChild"
"__call find bound"
Error: Call to private method UsesTrait::find() from scope Base
"extends:bound"
Error: Call to undefined method stdClass::find()
