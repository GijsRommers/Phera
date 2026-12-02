<?php
namespace App;
function bound($x) { return strlen($x); }
function fresh($x) { return strlen($x); }
class Base {
    public static $hits = 0;
    public static function make() { static::$hits++; return static::class; }
    public static function who() { return static::make() . '/' . self::make() . '/' . static::$hits; }
}
class Kid extends Base {}
for ($i = 0; $i < 3; $i++) { $warm = bound('ab') . Base::who() . Kid::who(); }
\Phera\snapshot();
if (($_GET['declare'] ?? '') === '1') {
    eval('namespace App; function strlen($x) { return "ns:" . \strlen($x); }');
}
for ($i = 0; $i < 2; $i++) {
    echo bound('abc'), ' ', fresh('abcd'), ' ', Kid::who(), ' ', Base::who(), "\n";
}
