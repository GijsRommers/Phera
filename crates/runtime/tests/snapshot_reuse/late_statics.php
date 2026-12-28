<?php
// n <= 6
class Base { public static $x = 'base'; static function read() { return static::$x; } static function set($v) { static::$x = $v; }
  static function many() { for ($i = 0, $all = ''; $i < 3; $i++) $all .= static::$x; return $all; } }
class Same extends Base {}
class Other { public static $x = 'other'; }
class Closed { private static $x = 'closed'; }
// Bound before the snapshot: every request has it without binding it.
$bound = (function ($v) { if ($v) self::set($v); return self::read() . self::many(); })->bindTo(new Other, Base::class);
$own = fn() => Base::read() . Same::read() . Same::many();
Phera\snapshot();
$n = $_GET['n'];
echo $own(), ' ';
if ($n == 1) echo $bound(null), ' ', $bound('changed'), ' ', Other::$x, ' ';
if ($n == 2) { class Again extends Base { public static $x = 'again'; } echo Again::read(), Again::many(), ' '; Again::set('set'); echo Again::read(), ' '; }
if ($n == 3) { try { echo (function () { return self::read(); })->bindTo(new Closed, Base::class)(), ' '; } catch (Error $e) { echo $e->getMessage(), ' '; } }
if ($n == 4) { Same::set('same'); echo $bound(null), ' '; }
if ($n == 5) echo (function () { self::set('bound here'); return self::many(); })->bindTo(new Other, Same::class)(), ' ';
echo $own(), ' ', Base::$x, ' ', Other::$x;
if ($n == 6) echo ' ', (function () { return eval('return static::$x . self::$x;'); })->bindTo(new Other, Base::class)();
