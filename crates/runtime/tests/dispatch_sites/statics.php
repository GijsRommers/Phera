<?php
class Base {
    protected static $name = 'base';
    public static $shared = ['k' => ['x' => 1]];
    public static function create() { return new static; }
    public static function who() { return static::class . ':' . static::$name . ':' . self::$name; }
    public static function viaSelf() { return self::who(); }
    public static function viaStatic() { return static::who(); }
    public function inst() { return static::label() . '/' . self::label() . '/' . $this->plain(); }
    public function plain() { return 'plain:' . static::class; }
    public static function label() { return 'B:' . static::class; }
    private static function priv() { return 'base-priv'; }
    public static function callPriv() { return static::priv(); }
    public static function readShared($k) { return static::$shared[$k]['x'] ?? 'none'; }
}
class Child extends Base {
    protected static $name = 'child';
    public static function label() { return 'C:' . parent::label(); }
    public function inst() { return parent::inst() . '|' . parent::plain(); }
}
class Other extends Base { private static function priv() { return 'other-priv'; } }
class Facade {
    public static function __callStatic($name, $args) { return "magic:$name(" . implode(',', $args) . ")"; }
    public static function real() { return 'real'; }
}
for ($i = 0; $i < 3; $i++) {
    foreach ([Base::class, Child::class, Other::class] as $cls) {
        echo $cls::who(), ' ', $cls::viaStatic(), ' ', $cls::viaSelf(), "\n";
        echo (new $cls)->inst(), ' ', get_class($cls::create()), "\n";
        try { echo $cls::callPriv(), "\n"; } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
        echo $cls::readShared('k'), ' ', $cls::readShared('missing'), "\n";
    }
    echo Base::who(), Child::who(), Base::viaStatic(), Child::viaStatic(), Child::viaSelf(), "\n";
    echo Facade::get('a', 'b'), ' ', Facade::real(), ' ', Facade::other(), "\n";
}
