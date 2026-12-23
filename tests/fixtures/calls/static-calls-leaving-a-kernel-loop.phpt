--TEST--
A static method called from a loop keeps self, static and parent
--FILE--
<?php
// Static calls that a kernel loop runs keep their class when they leave it.
class A {
  static function go(int $n){ $s=0; for($i=0;$i<$n;$i++){ $s = self::mid(); } return $s; }
  static function par(int $n){ $s=0; for($i=0;$i<$n;$i++){ $s = self::mid(); } return $s; }
  static function mid(){ $x = 1; $y = 2 * $x; return static::name(); }
  static function name(){ return static::class . '/' . self::class . '/' . get_called_class(); }
  static function deep(){ $x = 0; $x += 3; $x = self::one($x); return self::name() . $x; }
  static function one($x){ return $x + self::two(); }
  static function two(){ $t = 0; for ($i = 0; $i < 3; $i++) $t += $i; return $t; }
  static function boom(){ $x = 1; $x += 1; throw new Exception(static::class); }
}
class B extends A { static function name(){ return 'B:' . parent::name(); }
  static function up(int $n){ $s=0; for($i=0;$i<$n;$i++){ $s = parent::mid(); } return $s; } 
  static function clo(int $n){ $f = static function() use ($n) { $s=0; for($i=0;$i<$n;$i++){ $s = self::mid(); $s = parent::mid(); $s .= A::mid(); } return $s; }; return $f(); } 
  function inst(int $n){ $s=0; for($i=0;$i<$n;$i++){ $s = parent::mid(); $s .= A::mid(); $s .= self::mid(); } return $s; }
}
class C extends B {}
function plain($n){ $s=0; for($i=0;$i<$n;$i++){ $s = A::mid(); $t = B::mid(); $u = C::deep(); } return "$s $t $u"; }
function tr($n){ for($i=0;$i<$n;$i++){ if ($i == $n-1) A::boom(); $q = A::two(); } }
for($k=0;$k<4;$k++){ $n = [1,30,20000,20000][$k];
 foreach (['A','B','C'] as $c) { echo $c::go($n), ' ', $c::par($n), "\n"; }
 foreach (['B','C'] as $c) { echo $c::up($n), ' ', $c::clo($n), ' ', (new $c)->inst($n), "\n"; }
 echo plain($n), "\n"; try { tr($n); } catch (Exception $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
}
class P2 { static function mk(){ $x = 1; $x += 1; return self::who(); } static function who(){ $y = 2; return static::nm(); } static function nm(){ return static::class; }
 static function cnt($n){ $t = 0; for ($i = 0; $i < $n; $i++) { $t += 1; } return $t; } }
class C2 extends P2 { static function run(){ $s = 0; for ($i = 0; $i < 3000; $i++) { $s = parent::mk(); } return $s; }
 static function run2(){ $s = 0; for ($i = 0; $i < 3000; $i++) { $s += parent::zero(); } return $s; } 
 static function zero2(){ return 3; } }
abstract class Q2 { private static $n = 0; const LIM = 5; static function step(){ $a = 1; $a += self::LIM; self::$n += $a; return self::$n; } static function err(){ $z = 0; $z += 1; return $z + self::nope(); } }
echo C2::run(), "\n";
function lp(){ $s = 0; for ($i = 0; $i < 5000; $i++) { $s = Q2::step(); } return $s; } echo lp(), "\n";
function lq(){ $s = 0; for ($i = 0; $i < 5000; $i++) { $s = Q2::err(); } return $s; } try { lq(); } catch (Error $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
function lr(){ $s = 0; for ($i = 0; $i < 500; $i++) { $s = P2::mk(); } return $s; } echo lr(), "\n";
?>
--EXPECTF--
A/A/A A/A/A
B:B/A/B B:B/A/B
B:C/A/C B:C/A/C
B:B/A/B B:B/A/BA/A/A B:B/A/BA/A/AB:B/A/B
B:C/A/C B:C/A/CA/A/A B:C/A/CA/A/AB:C/A/C
A/A/A B:B/A/B C/A/C6
A
#0 %s(20): A::boom()
#1 %s(24): tr(1)
#2 {main}
A/A/A A/A/A
B:B/A/B B:B/A/B
B:C/A/C B:C/A/C
B:B/A/B B:B/A/BA/A/A B:B/A/BA/A/AB:B/A/B
B:C/A/C B:C/A/CA/A/A B:C/A/CA/A/AB:C/A/C
A/A/A B:B/A/B C/A/C6
A
#0 %s(20): A::boom()
#1 %s(24): tr(30)
#2 {main}
A/A/A A/A/A
B:B/A/B B:B/A/B
B:C/A/C B:C/A/C
B:B/A/B B:B/A/BA/A/A B:B/A/BA/A/AB:B/A/B
B:C/A/C B:C/A/CA/A/A B:C/A/CA/A/AB:C/A/C
A/A/A B:B/A/B C/A/C6
A
#0 %s(20): A::boom()
#1 %s(24): tr(20000)
#2 {main}
A/A/A A/A/A
B:B/A/B B:B/A/B
B:C/A/C B:C/A/C
B:B/A/B B:B/A/BA/A/A B:B/A/BA/A/AB:B/A/B
B:C/A/C B:C/A/CA/A/A B:C/A/CA/A/AB:C/A/C
A/A/A B:B/A/B C/A/C6
A
#0 %s(20): A::boom()
#1 %s(24): tr(20000)
#2 {main}
C2
30000
Call to undefined method Q2::nope()
#0 %s(34): Q2::err()
#1 %s(34): lq()
#2 {main}
P2
