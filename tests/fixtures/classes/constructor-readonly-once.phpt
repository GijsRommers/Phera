--TEST--
A constructor gives a readonly property its one value
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
// Prints what `$body` writes on the first round, and how many of 300 rounds wrote it.
function rounds(callable $body) {
    $same = 0;
    for ($i = 0; $i < 300; $i++) {
        ob_start();
        try { $body(); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' on line ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
        $text = ob_get_clean();
        $first ??= $text;
        $same += $text === $first;
    }
    echo $first, "-- $same\n";
}

class Twice { public readonly int $a; function __construct(int $a) { $this->a = $a; $this->a = $a + 1; } }
class TwicePromoted { function __construct(public readonly int $a) { $this->a = 2; } }
final class Pair { public readonly int $a; public readonly array $b; function __construct(int $a, array $b = []) { $this->a = $a; $this->b = $b; }
    function with($a) { $new = clone $this; $new->a = $a; return $new; } function drop() { unset($this->a); } }
class Copy { function __construct(public readonly array $a) {} function __clone() { $this->a = [2]; } }
class CopyTwice { function __construct(public readonly array $a) {} function __clone() { $this->a = [2]; $this->a = [3]; } }
class Later { public readonly int $a; function set($a) { $this->a = $a; } }
class Child extends Pair2 { function __construct($a) { $this->a = $a; } } class Pair2 { public readonly int $a; }
rounds(function () { new Twice(1); });
rounds(function () { new TwicePromoted(1); });
rounds(function () { $o = new Pair(1, [2]); var_dump($o); $o->a = 5; });
rounds(function () { $o = new Pair(1); $o->__construct(2); });
rounds(function () { (new Pair(1))->with(3); });
rounds(function () { (new Pair(1))->drop(); });
rounds(function () { var_dump(clone new Copy([1])); });
rounds(function () { clone new CopyTwice([1]); });
rounds(function () { $o = new Later; $o->set(1); var_dump($o); $o->set(2); });
rounds(function () { $o = new Later; $o->set('x'); });
rounds(function () { var_dump(new Child(4)); });
rounds(function () { $o = new Later; $o->a = 1; });
--EXPECT--
Error: Cannot modify readonly property Twice::$a on line 16
#0 FILE(24): Twice->__construct(1)
#1 FILE(8): {closure:FILE:24}()
#2 FILE(24): rounds(Object(Closure))
#3 {main}
-- 300
Error: Cannot modify readonly property TwicePromoted::$a on line 17
#0 FILE(25): TwicePromoted->__construct(1)
#1 FILE(8): {closure:FILE:25}()
#2 FILE(25): rounds(Object(Closure))
#3 {main}
-- 300
object(Pair)#3 (2) {
  ["a"]=>
  int(1)
  ["b"]=>
  array(1) {
    [0]=>
    int(2)
  }
}
Error: Cannot modify readonly property Pair::$a on line 26
#0 FILE(8): {closure:FILE:26}()
#1 FILE(26): rounds(Object(Closure))
#2 {main}
-- 101
Error: Cannot modify readonly property Pair::$a on line 18
#0 FILE(27): Pair->__construct(2)
#1 FILE(8): {closure:FILE:27}()
#2 FILE(27): rounds(Object(Closure))
#3 {main}
-- 300
Error: Cannot modify readonly property Pair::$a on line 19
#0 FILE(28): Pair->with(3)
#1 FILE(8): {closure:FILE:28}()
#2 FILE(28): rounds(Object(Closure))
#3 {main}
-- 300
Error: Cannot unset readonly property Pair::$a on line 19
#0 FILE(29): Pair->drop()
#1 FILE(8): {closure:FILE:29}()
#2 FILE(29): rounds(Object(Closure))
#3 {main}
-- 300
object(Copy)#6 (1) {
  ["a"]=>
  array(1) {
    [0]=>
    int(2)
  }
}
-- 150
Error: Cannot modify readonly property CopyTwice::$a on line 21
#0 FILE(31): CopyTwice->__clone()
#1 FILE(8): {closure:FILE:31}()
#2 FILE(31): rounds(Object(Closure))
#3 {main}
-- 300
object(Later)#2 (1) {
  ["a"]=>
  int(1)
}
Error: Cannot modify readonly property Later::$a on line 22
#0 FILE(32): Later->set(2)
#1 FILE(8): {closure:FILE:32}()
#2 FILE(32): rounds(Object(Closure))
#3 {main}
-- 101
TypeError: Cannot assign string to property Later::$a of type int on line 22
#0 FILE(33): Later->set('x')
#1 FILE(8): {closure:FILE:33}()
#2 FILE(33): rounds(Object(Closure))
#3 {main}
-- 300
object(Child)#2 (1) {
  ["a"]=>
  int(4)
}
-- 300
Error: Cannot modify protected(set) readonly property Later::$a from global scope on line 35
#0 FILE(8): {closure:FILE:35}()
#1 FILE(35): rounds(Object(Closure))
#2 {main}
-- 300
