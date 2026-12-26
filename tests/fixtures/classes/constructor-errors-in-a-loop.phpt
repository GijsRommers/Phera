--TEST--
Arguments that a constructor refuses, or converts, on every round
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

interface Logs {} class Log implements Logs {} class Other {}
class Ints { public $t; function __construct(public int $a, int $unstored = 0) { } }
class IntsClassic { private int $a; function __construct(int $a, int $unstored = 0) { $this->a = $a; } }
class PropertyOnly { public int $a; function __construct($a) { $this->a = $a; } }
class Typed { private Logs $l; function __construct(Logs $l) { $this->l = $l; } }
class Narrow { private Log $l; function __construct(Logs $l) { $this->l = $l; } }
class Three { function __construct(public $a, public $b, public $c = 3) {} }
class Unused { function __construct(public $a, int $unused) {} }
function warm($n, $unused) { for ($i = 0; $i < $n; $i++) { $o = new Unused($i, $unused); } return $o; }
var_dump(warm(3000, 1));
try { var_dump(warm(3000, 'x')); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
rounds(function () { var_dump(new Ints('5'), new IntsClassic('6'), new PropertyOnly('7')); });
rounds(function () { new Ints('x'); });
rounds(function () { new Ints(1, 'x'); });
rounds(function () { new IntsClassic(1, []); });
rounds(function () { new PropertyOnly('x'); });
rounds(function () { new Typed(new Other); });
rounds(function () { new Narrow(new class implements Logs {}); });
rounds(function () { new Three(1); });
rounds(function () { new Three(b: 1); });
rounds(function () { new Three(1, 2, nope: 3); });
rounds(function () { new Three(1, 2, a: 3); });
rounds(function () { var_dump(new Three(1, 2, 3, 4)); });
set_error_handler(function ($no, $text) { echo "[$text]\n"; return true; });
rounds(function () { var_dump(new Three($nothing, 2)); });
rounds(function () { new Three(1, (function () { throw new Exception('argument'); })()); });
--EXPECT--
object(Unused)#3 (1) {
  ["a"]=>
  int(2999)
}
Unused::__construct(): Argument #2 ($unused) must be of type int, string given, called in FILE on line 24
object(Ints)#4 (2) {
  ["t"]=>
  NULL
  ["a"]=>
  int(5)
}
object(IntsClassic)#5 (1) {
  ["a":"IntsClassic":private]=>
  int(6)
}
object(PropertyOnly)#6 (1) {
  ["a"]=>
  int(7)
}
-- 150
TypeError: Ints::__construct(): Argument #1 ($a) must be of type int, string given, called in FILE on line 28 on line 17
#0 FILE(28): Ints->__construct('x')
#1 FILE(8): {closure:FILE:28}()
#2 FILE(28): rounds(Object(Closure))
#3 {main}
-- 300
TypeError: Ints::__construct(): Argument #2 ($unstored) must be of type int, string given, called in FILE on line 29 on line 17
#0 FILE(29): Ints->__construct(1, 'x')
#1 FILE(8): {closure:FILE:29}()
#2 FILE(29): rounds(Object(Closure))
#3 {main}
-- 300
TypeError: IntsClassic::__construct(): Argument #2 ($unstored) must be of type int, array given, called in FILE on line 30 on line 18
#0 FILE(30): IntsClassic->__construct(1, Array)
#1 FILE(8): {closure:FILE:30}()
#2 FILE(30): rounds(Object(Closure))
#3 {main}
-- 300
TypeError: Cannot assign string to property PropertyOnly::$a of type int on line 19
#0 FILE(31): PropertyOnly->__construct('x')
#1 FILE(8): {closure:FILE:31}()
#2 FILE(31): rounds(Object(Closure))
#3 {main}
-- 300
TypeError: Typed::__construct(): Argument #1 ($l) must be of type Logs, Other given, called in FILE on line 32 on line 20
#0 FILE(32): Typed->__construct(Object(Other))
#1 FILE(8): {closure:FILE:32}()
#2 FILE(32): rounds(Object(Closure))
#3 {main}
-- 300
TypeError: Cannot assign Logs@anonymous to property Narrow::$l of type Log on line 21
#0 FILE(33): Narrow->__construct(Object(Logs@anonymous))
#1 FILE(8): {closure:FILE:33}()
#2 FILE(33): rounds(Object(Closure))
#3 {main}
-- 300
ArgumentCountError: Too few arguments to function Three::__construct(), 1 passed in FILE on line 34 and at least 2 expected on line 22
#0 FILE(34): Three->__construct(1)
#1 FILE(8): {closure:FILE:34}()
#2 FILE(34): rounds(Object(Closure))
#3 {main}
-- 300
ArgumentCountError: Three::__construct(): Argument #1 ($a) not passed on line 22
#0 FILE(35): Three->__construct(NULL, 1)
#1 FILE(8): {closure:FILE:35}()
#2 FILE(35): rounds(Object(Closure))
#3 {main}
-- 300
Error: Unknown named parameter $nope on line 36
#0 FILE(8): {closure:FILE:36}()
#1 FILE(36): rounds(Object(Closure))
#2 {main}
-- 300
Error: Named parameter $a overwrites previous argument on line 37
#0 FILE(8): {closure:FILE:37}()
#1 FILE(37): rounds(Object(Closure))
#2 {main}
-- 300
object(Three)#4 (3) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(2)
  ["c"]=>
  int(3)
}
-- 300
[Undefined variable $nothing]
object(Three)#5 (3) {
  ["a"]=>
  NULL
  ["b"]=>
  int(2)
  ["c"]=>
  int(3)
}
-- 300
Exception: argument on line 41
#0 FILE(41): {closure:{closure:FILE:41}:41}()
#1 FILE(8): {closure:FILE:41}()
#2 FILE(41): rounds(Object(Closure))
#3 {main}
-- 300
