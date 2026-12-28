--TEST--
A converted result that nobody uses is reported while its function runs
--FILE--
<?php
// The error handler and the destructors see the functions that PHP shows them.
function trace($frames) { return implode(' < ', array_map(fn($f) => str_starts_with($f['function'], '{closure') ? 'closure' : $f['function'], $frames)); }
class D { public $n; function __construct($n) { $this->n = $n; } function __destruct() { echo " drop $this->n in ", trace(debug_backtrace()), "\n"; } }
function whole($v): int { $d = new D('local'); return $v * 1.5; }
function text($v): int { return $v . ''; }
function word($v): string { return $v * 1.5; }
function both($v): int { try { return $v * 1.5; } finally { echo "finally\n"; } }
function loop($v): int { foreach ([new D('walked')] as $x) return $v * 1.5; }
function refused($v): int { return $v . 'x'; }
class C { function m($v): int { return $v * 1.5; } static function s($v): ?int { return $v * 1.5; } }
function all($tag) {
  $keep = new D("keep $tag"); $o = new C;
  foreach (['whole', 'text', 'word', 'both', 'loop'] as $f) { echo "$f\n"; $f(3.5 * ($f == 'text' ? 0 : 1) . ($f == 'text' ? '1.5' : '')); echo "after $f\n"; }
  whole(3); both(3); loop(3); text('1.5'); word(3); $o->m(3); C::s(3); (void) whole(3); @whole(3); $x = whole(3); echo $x, "\n";
  $c = [new D('cycle')]; $c[0]->n = 'c'; $c = null; whole(3); $o->m(1); 
  try { refused(3); } catch (TypeError $e) { echo $e->getMessage(), trace($e->getTrace()), "\n"; }
}
error_reporting(E_ALL);
set_error_handler(function ($n, $m) { echo "[$m in ", trace(debug_backtrace()), "]\n"; $t = new D('handler'); unset($t); return true; });
for ($i = 0; $i < 3; $i++) all($i);
set_error_handler(function ($n, $m) { throw new Exception($m); });
foreach (['whole', 'both', 'loop', 'word', 'text'] as $f) { try { $f($f == 'text' ? '1.5' : 3); echo "none\n"; } catch (TypeError $e) { echo $e->getMessage(), ' ', trace($e->getTrace()), ' after ', trace($e->getPrevious()->getTrace()), "\n"; } }
function direct() { $k = new D('direct'); try { whole(3); } catch (TypeError $e) { echo $e->getMessage(), ' ', trace($e->getTrace()), ' after ', trace($e->getPrevious()->getTrace()), "\n"; } try { both(3); } catch (TypeError $e) { echo $e->getMessage(), "\n"; } }
direct(); direct();
--EXPECT--
whole
[Implicit conversion from float 5.25 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
after whole
text
[Implicit conversion from float-string "01.5" to int loses precision in closure < text < all]
 drop handler in __destruct < closure < text < all
after text
word
after word
both
[Implicit conversion from float 5.25 to int loses precision in closure < both < all]
 drop handler in __destruct < closure < both < all
finally
after both
loop
[Implicit conversion from float 5.25 to int loses precision in closure < loop < all]
 drop handler in __destruct < closure < loop < all
 drop walked in __destruct < all
after loop
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < both < all]
 drop handler in __destruct < closure < both < all
finally
[Implicit conversion from float 4.5 to int loses precision in closure < loop < all]
 drop handler in __destruct < closure < loop < all
 drop walked in __destruct < all
[Implicit conversion from float-string "1.5" to int loses precision in closure < text < all]
 drop handler in __destruct < closure < text < all
[Implicit conversion from float 4.5 to int loses precision in closure < m < all]
 drop handler in __destruct < closure < m < all
[Implicit conversion from float 4.5 to int loses precision in closure < s < all]
 drop handler in __destruct < closure < s < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
4
 drop c in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 1.5 to int loses precision in closure < m < all]
 drop handler in __destruct < closure < m < all
refused(): Return value must be of type int, string returnedrefused < all
 drop keep 0 in __destruct
whole
[Implicit conversion from float 5.25 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
after whole
text
[Implicit conversion from float-string "01.5" to int loses precision in closure < text < all]
 drop handler in __destruct < closure < text < all
after text
word
after word
both
[Implicit conversion from float 5.25 to int loses precision in closure < both < all]
 drop handler in __destruct < closure < both < all
finally
after both
loop
[Implicit conversion from float 5.25 to int loses precision in closure < loop < all]
 drop handler in __destruct < closure < loop < all
 drop walked in __destruct < all
after loop
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < both < all]
 drop handler in __destruct < closure < both < all
finally
[Implicit conversion from float 4.5 to int loses precision in closure < loop < all]
 drop handler in __destruct < closure < loop < all
 drop walked in __destruct < all
[Implicit conversion from float-string "1.5" to int loses precision in closure < text < all]
 drop handler in __destruct < closure < text < all
[Implicit conversion from float 4.5 to int loses precision in closure < m < all]
 drop handler in __destruct < closure < m < all
[Implicit conversion from float 4.5 to int loses precision in closure < s < all]
 drop handler in __destruct < closure < s < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
4
 drop c in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 1.5 to int loses precision in closure < m < all]
 drop handler in __destruct < closure < m < all
refused(): Return value must be of type int, string returnedrefused < all
 drop keep 1 in __destruct
whole
[Implicit conversion from float 5.25 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
after whole
text
[Implicit conversion from float-string "01.5" to int loses precision in closure < text < all]
 drop handler in __destruct < closure < text < all
after text
word
after word
both
[Implicit conversion from float 5.25 to int loses precision in closure < both < all]
 drop handler in __destruct < closure < both < all
finally
after both
loop
[Implicit conversion from float 5.25 to int loses precision in closure < loop < all]
 drop handler in __destruct < closure < loop < all
 drop walked in __destruct < all
after loop
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < both < all]
 drop handler in __destruct < closure < both < all
finally
[Implicit conversion from float 4.5 to int loses precision in closure < loop < all]
 drop handler in __destruct < closure < loop < all
 drop walked in __destruct < all
[Implicit conversion from float-string "1.5" to int loses precision in closure < text < all]
 drop handler in __destruct < closure < text < all
[Implicit conversion from float 4.5 to int loses precision in closure < m < all]
 drop handler in __destruct < closure < m < all
[Implicit conversion from float 4.5 to int loses precision in closure < s < all]
 drop handler in __destruct < closure < s < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
4
 drop c in __destruct < all
[Implicit conversion from float 4.5 to int loses precision in closure < whole < all]
 drop handler in __destruct < closure < whole < all
 drop local in __destruct < all
[Implicit conversion from float 1.5 to int loses precision in closure < m < all]
 drop handler in __destruct < closure < m < all
refused(): Return value must be of type int, string returnedrefused < all
 drop keep 2 in __destruct
 drop local in __destruct
whole(): Return value must be of type int, float returned whole after closure < whole
finally
both(): Return value must be of type int, float returned both after closure < both
 drop walked in __destruct
loop(): Return value must be of type int, float returned loop after closure < loop
none
text(): Return value must be of type int, string returned text after closure < text
 drop local in __destruct < direct
whole(): Return value must be of type int, float returned whole < direct after closure < whole < direct
finally
both(): Return value must be of type int, float returned
 drop direct in __destruct
 drop local in __destruct < direct
whole(): Return value must be of type int, float returned whole < direct after closure < whole < direct
finally
both(): Return value must be of type int, float returned
 drop direct in __destruct
