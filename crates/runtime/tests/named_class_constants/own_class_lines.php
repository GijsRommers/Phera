<?php
class L { const S = 's'; const I = 2; const F = 1.5;
 function a() { return match ($n) {
   self::S => 1,
   self::I => 2,
   default => 0 }; }
 function b() { return match ($n) {
   self::F => 1,
   self::S => 2,
   default => 0 }; }
 function c() { switch ($n) {
   case self::S: return 1;
   case self::I: return 2; } return 0; }
 function d() { return $n
    . self::S
    . $m; }
 function e() { return self::S
    . $n
    . self::S; }
 function f() { return self::I
    + $n; }
 function g() { return in_array($n, [self::S, self::I], true); }
 function h() { return $n[
     self::S]; }
 function i() { return [][
     self::S]; }
 function j() { return self::S - 1; }
 function k() { $a = []; return $a[
     self::S
     ] . self::S[
     9]; }
 function l() { return self::S
     ->foo; }
 function m() { return intdiv(
     self::I,
     0 * self::I); }
 function n($x) { return match (true) {
     $x === self::S => 1, $n === self::I => 2, default => 3 }; }
 function o() { return self::S <=> $n || self::I === $n; }
 function p() { return "a$n" . self::S . "b$m"; }
 function q() { return match ($n) { 's' => 1, self::I => 2, default => 0 }; }
 function r() { $z = &$n[self::S]; return $n; }
 function s() { return match (self::S) { 'x' => 1 }; }
 function t() { return match (self::S) { self::S => 'yes' }; }
 function v() { return clone self::S; }
}
set_error_handler(function ($n, $m, $f, $l) { echo "  [$n] $m @$l\n"; return true; });
foreach (range("a", "v") as $f) { if ($f === "u") continue; echo "$f:\n"; try { echo '  ', json_encode((new L)->$f(1)), "\n"; } catch (Throwable $e) { echo '  ', get_class($e), ' ', $e->getMessage(), ' @', $e->getLine(), "\n"; } }
class W { const S = 's'; const T = 't'; const I = 2; const J = 3; const F = 1.5; const N = '7';
 function a() { switch ($n) {
   case 1 + 1: return 1;
   case 2 + 2: return 1; } }
 function b() { switch ($n) {
   case self::S: return 1;
   case self::T: return 1;
   case self::S . 'x': return 1;
   case self::T: return 1; } }
 function c() { switch ($n) {
   case self::S: return 1;
   case self::I: return 1;
   case self::T: return 1;
   case self::J: return 1; } }
 function d() { switch ($n) {
   case self::F: return 1;
   case self::I: return 1; } }
 function e() { switch ($n) {
   case self::N: return 1;
   case self::S: return 1; } }
 function f() { switch ($n) {
   case self::I: return 1;
   case 5: return 1;
   case self::J: return 1;
   case 1 + 2: return 1;
   case 9: return 1;
   case 10: return 1; } }
 function g() { switch ($n) {
   case self::S: return 1;
   case 'five': return 1;
   case self::T: return 1;
   case 'a' . 'b': return 1;
   case 'nine': return 1;
   case 'ten': return 1;
   case 'eleven': return 1;
   case 'twelve': return 1;
   case 'thirteen': return 1; } }
 function h() { switch (
     $n
   ) {
   case self::S: return 1;
   case self::T: return 1; } }
 function i() { switch ($n) {
   case 's': return 1;
   case 2: return 1;
   case true ? $m : 3: return 1; } }
 function j() { return match (
     $n
   ) {
     self::F => 1,
     self::S => 2, 5 => 3, default => 4 }; }
}
foreach (range('a', 'j') as $f) { echo "$f:\n"; echo '  ', json_encode((new W)->$f()), "\n"; }
function joined() { switch ($n) {
   case 'a' .
     'b': break;
   case 'a' . 1: break;
   case 'c' . -1: break;
   case 'a' . true: break;
   case 'x': break; }
 return match ($n) {
   'a' . 'b' => 1,
   'c' . 1 => 2,
   'z' . 'y'
      . 'q' => 3,
   1.5 => 4,
   default => 0 }; }
echo json_encode(joined()), "\n";
