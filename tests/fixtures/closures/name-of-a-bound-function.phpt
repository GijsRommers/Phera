--TEST--
A closure of a function that was bound runs in the scope it was bound in
--FILE--
<?php
set_error_handler(function (int $level, string $message) { echo 'Warning: ', $message, "\n"; return true; });
function plain($a) { return $a; }
for ($i = 0; $i < 2; ++$i) {
    $bound = Closure::bind(plain(...), new ArrayObject, null);
    is_callable($bound, true, $name);
    var_dump($name, $bound, $bound == plain(...), $bound == clone $bound);
    var_dump((new ReflectionFunction($bound))->getName(), (new ReflectionFunction($bound))->getClosureScopeClass()->name);
    var_dump($bound->bindTo(new ArrayObject));
}
--EXPECT--
string(14) "Closure::plain"
object(Closure)#4 (3) {
  ["function"]=>
  string(14) "Closure::plain"
  ["this"]=>
  object(ArrayObject)#3 (1) {
    ["storage":"ArrayObject":private]=>
    array(0) {
    }
  }
  ["parameter"]=>
  array(1) {
    ["$a"]=>
    string(10) "<required>"
  }
}
bool(false)
bool(true)
string(5) "plain"
string(7) "Closure"
Warning: Cannot bind method Closure::plain() to object of class ArrayObject, this will be an error in PHP 9
NULL
string(14) "Closure::plain"
object(Closure)#6 (3) {
  ["function"]=>
  string(14) "Closure::plain"
  ["this"]=>
  object(ArrayObject)#2 (1) {
    ["storage":"ArrayObject":private]=>
    array(0) {
    }
  }
  ["parameter"]=>
  array(1) {
    ["$a"]=>
    string(10) "<required>"
  }
}
bool(false)
bool(true)
string(5) "plain"
string(7) "Closure"
Warning: Cannot bind method Closure::plain() to object of class ArrayObject, this will be an error in PHP 9
NULL
