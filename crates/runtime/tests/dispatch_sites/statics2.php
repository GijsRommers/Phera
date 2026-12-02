<?php
trait Makes {
    public static function make() { return self::class . '>' . static::class . '>' . self::tag(); }
    private static function tag() { return 'tag:' . self::class; }
}
class P { use Makes; }
class Q { use Makes; }
class R extends Q {}
class Box {
    private static function secret() { return 'box-secret'; }
    protected static function prot() { return 'box-prot'; }
    public static function open() { return self::secret() . ',' . static::prot(); }
    public static function __callStatic($n, $a) { return "box-magic:$n"; }
    public function viaThis() { return static::inst() . ';' . self::inst() . ';' . parent_less(); }
    public function inst() { return 'inst:' . static::class; }
    public function closure() { return (function () { return static::prot() . '+' . self::secret(); })(); }
}
function parent_less() { return 'fn'; }
class Crate extends Box {
    protected static function prot() { return 'crate-prot'; }
    public static function peek() { return parent::prot() . '/' . static::prot() . '/' . self::prot(); }
    public function inst() { return 'crate-inst:' . static::class; }
}
function mixed_calls() {
    $out = [];
    $out[] = P::make();
    $out[] = Q::make();
    $out[] = R::make();
    $out[] = Box::open();
    $out[] = Crate::open();
    $out[] = Crate::peek();
    $out[] = Box::secret();   // private from outside: __callStatic
    $out[] = Box::prot();     // protected from outside: __callStatic
    $out[] = (new Box)->viaThis();
    $out[] = (new Crate)->viaThis();
    $out[] = (new Crate)->closure();
    return implode(' ', $out);
}
for ($i = 0; $i < 4; $i++) { echo mixed_calls(), "\n"; }
abstract class Shape { abstract public static function sides(): int; public static function describe() { return static::class . '=' . static::sides(); } }
class Tri extends Shape { public static function sides(): int { return 3; } }
class Sq extends Shape { public static function sides(): int { return 4; } }
for ($i = 0; $i < 3; $i++) {
    foreach ([Tri::class, Sq::class, Tri::class] as $c) { echo $c::describe(), ' '; }
    try { echo Shape::describe(); } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(); }
    echo "\n";
}
