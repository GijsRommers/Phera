--TEST--
An error of a parameter has the line of that parameter
--FILE--
<?php
function a(
    $x,
    int
    $y = 1,
    #[SensitiveParameter]
    string|int
    ...$z
) {}
try { a(1, 'x'); } catch (TypeError $e) { echo $e->getLine(), "\n"; }
try { a(1, 1, 1, []); } catch (TypeError $e) { echo $e->getLine(), "\n"; }
try { a(); } catch (Error $e) { echo $e->getLine(), "\n"; }
function b(
  $x,
  $y
) { }
try { b(1); } catch (Error $e) { echo $e->getLine(), "\n"; }
try { b(y: 1); } catch (Error $e) { echo $e->getLine(), "\n"; }
$c = fn(
  int $a,
  int $b = UNDEF,
) => 1;
try { $c(1.5); } catch (Error $e) { echo $e->getLine(), "\n"; }
try { array_map($c, ['a']); } catch (Error $e) { echo $e->getLine(), "\n"; }
class T { function __toString() { echo (new Exception)->getTraceAsString(), "\n"; throw new Exception; } }
function s(
  $a,
  string $b,
  int $c
) {}
try { s(1, new T, 1); } catch (Exception $e) { echo $e->getLine(), "\n"; }
--EXPECTF--
4
7
3
15
14

Deprecated: Implicit conversion from float 1.5 to int loses precision in %s on line 20
21
20
#0 %s(28): T->__toString()
#1 %s(31): s(1, Object(T), 1)
#2 {main}
25
