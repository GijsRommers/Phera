--TEST--
Warnings, handlers that throw and destructors around the call of a closure in a variable
--FILE--
<?php
class D { static $c = 0; public $id; function __construct() { $this->id = ++self::$c; } function __destruct() { echo "~{$this->id} "; } }
class I { function __invoke($a = 0) { echo 'invoke '; return $a; } function __destruct() { echo '~I '; } }
class T { public int $p = 3; public $q; }
function give($x = null) { echo 'give '; return $x; }
function hold($held) { return function ($a = 0) use ($held) { echo "in{$held->id} "; return $a; }; }
$tests = [
 'undefined callee' => function () { return $f(1); },
 'undefined callee, undefined argument' => function () { return $f($u); },
 'undefined callee, call as argument' => function () { return $f(give(1)); },
 'null callee' => function ($f = null) { return $f($u); },
 'int callee' => function ($f = 5) { return $f(give($u)); },
 'undefined argument' => function () { $f = hold(new D); return $f($u); },
 'two undefined arguments' => function () { $f = hold(new D); return $f($u, $v); },
 'undefined offset argument' => function () { $f = hold(new D); $a = []; return $f($a[$u]); },
 'temporary argument' => function () { $f = hold(new D); $f(new D); echo 'after '; },
 'temporary result' => function () { $f = fn() => new D; $f(); echo 'after '; },
 'result in a condition' => function () { $f = fn() => new D; if ($f()) echo 'then '; echo 'after '; },
 'result negated' => function () { $f = fn() => new D; $b = new D; $b = !$f(); echo 'after '; },
 'result of a ternary' => function () { $f = fn() => new D; $x = $f() ? 1 : 2; echo 'after '; return $x; },
 'result of ?:' => function () { $f = fn($a) => $a; $x = $f(null) ?: $f(new D); echo 'after '; },
 'result of ??' => function () { $f = fn($a) => $a; $f(null) ?? $f(new D); echo 'after '; },
 'result in match' => function () { $f = fn() => new D; $x = match ($f()) { 1 => 2, default => 'd' }; echo 'after '; return $x; },
 'result in switch' => function () { $f = fn() => new D; switch ($f()) { case 1: echo 'one '; default: echo 'default '; } echo 'after '; },
 'result in foreach' => function () { $f = fn() => [new D]; foreach ($f() as $x) echo 'body '; unset($x); echo 'after '; },
 'result instanceof' => function () { $f = fn() => new D; $x = $f() instanceof D; echo 'after '; return $x; },
 'result, element of it' => function () { $f = fn() => [new D, 5]; $x = $f()[1]; echo 'after '; return $x; },
 'result, property of it' => function () { $f = fn() => new D; $x = $f()->id; echo 'after '; return $x; },
 'replaced by its argument' => function () { $f = hold(new D); $x = $f($f = null); echo 'after '; return $x; },
 'replaced by a later argument' => function () { $f = hold(new D); $x = $f(1, $f = new D); echo 'after '; return $x; },
 'unset while it runs' => function () { $d = new D; $f = function () use (&$f, $d) { $f = null; echo 'body '; return $d->id; }; unset($d); $x = $f(); echo 'after '; return $x; },
 'assigned over with its result' => function () { $f = hold(new D); $f = $f($u); echo 'after '; return $f; },
 'assigned over, compound' => function () { $f = fn($a) => $a; $g = 1; $g .= $f($u); return $g; },
 'to a typed property' => function () { $o = new T; $f = fn($a) => $a; try { $o->p = $f($u); } finally { echo $o->p, ' '; } },
 'undefined for a typed property' => function () { $o = new T; $f = fn($a) => $a; $f($o->p = $u); return $o->p; },
 'invokable object' => function () { $f = new I; $f($u); $f = null; echo 'after '; },
 'invokable object, new' => function () { (new I)($u); echo 'after '; },
 'either of two' => function () { $f = hold(new D); $x = ($n ?: $f)($u); echo 'after '; return $x; },
 'or null' => function () { $f = hold(new D); $x = ($n ?? $f)(new D); echo 'after '; },
 'in an arm' => function () { $f = hold(new D); $x = $f(0) ? new D : $f(new D); $x = null; echo 'after '; },
 'chained' => function () { $f = fn() => hold(new D); $x = $f()(new D); $x = null; echo 'after '; },
 'nested' => function () { $f = hold(new D); $x = $f($f(new D)); $x = null; echo 'after '; },
 'both as operands' => function () { $f = fn($a) => $a; return $f($u) + $f($v); },
 'operand and undefined' => function () { $f = fn($a) => 1; return $u + $f($v) . $w; },
 'as a key' => function () { $f = fn($a) => $a; $a = ['' => 1]; $a[$f($u)] = $v; return $a; },
 'spread undefined' => function () { $f = hold(new D); return $f(...$u); },
 'spread temporary' => function () { $f = hold(new D); $f(...[new D]); echo 'after '; },
 'first class callable of it' => function () { $f = hold(new D); $g = $f(...); $f = null; echo 'dropped '; $g($u); $g = null; echo 'after '; },
 'throws inside' => function () { $f = function () { $d = new D; throw new Exception('inside'); }; try { $f(new D); } catch (Exception $e) { echo $e->getMessage(), ' '; unset($e); } echo 'after '; },
 'finally' => function () { $f = hold(new D); try { return $f(new D); } finally { echo 'finally '; } },
 'hot loop' => function () { $f = hold(new D); $s = 0; ob_start(); for ($i = 0; $i < 3000; $i++) { $s += $f($i); if ($i === 2990) { $f = fn($a) => $a; echo 'x'; } } echo substr(ob_get_clean(), -25), ' '; return $s; },
 'hot loop, undefined at the end' => function () { $f = fn($a) => $a; $s = 0; $n = 1; for ($i = 0; $i < 3000; $i++) { if ($i === 2999) unset($n); $s += $f($n); } return $s; },
 'hot loop, callee gone at the end' => function () { $f = hold(new D); ob_start(); for ($i = 0; $i < 3000; $i++) { if ($i === 2999) { unset($f); echo substr(ob_get_clean(), -9), ' '; } $f($i); } },
];
foreach (['prints', 'throws'] as $mode) {
    echo "--- a handler that $mode\n";
    set_error_handler(function ($l, $m) use ($mode) { echo "<$m> "; if ($mode === 'throws') throw new Exception("E:$m"); return true; });
    foreach ($tests as $name => $test) {
        D::$c = 0; echo "$name: ";
        try { echo '= ', json_encode($test()); }
        catch (Throwable $e) { for ($x = $e; $x; $x = $x->getPrevious()) echo ' ! ', get_class($x), ' ', $x->getMessage(); unset($e, $x); }
        echo "\n";
    }
}
--EXPECT--
--- a handler that prints
undefined callee: = <Undefined variable $f>  ! Error Value of type null is not callable
undefined callee, undefined argument: = <Undefined variable $f>  ! Error Value of type null is not callable
undefined callee, call as argument: = <Undefined variable $f>  ! Error Value of type null is not callable
null callee: =  ! Error Value of type null is not callable
int callee: =  ! Error Value of type int is not callable
undefined argument: = <Undefined variable $u> in1 ~1 null
two undefined arguments: = <Undefined variable $u> <Undefined variable $v> in1 ~1 null
undefined offset argument: = <Undefined variable $u> <Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> in1 ~1 null
temporary argument: = in1 ~2 after ~1 null
temporary result: = ~1 after null
result in a condition: = ~1 then after null
result negated: = ~2 ~1 after null
result of a ternary: = ~1 after 1
result of ?:: = after ~1 null
result of ??: = ~1 after null
result in match: = ~1 after "d"
result in switch: = <Object of class D could not be converted to int> one default ~1 after null
result in foreach: = body ~1 after null
result instanceof: = ~1 after true
result, element of it: = ~1 after 5
result, property of it: = ~1 after 1
replaced by its argument: = in1 ~1 after null
replaced by a later argument: = in1 ~1 after ~2 1
unset while it runs: = body ~1 after 1
assigned over with its result: = <Undefined variable $u> in1 ~1 after null
assigned over, compound: = <Undefined variable $u> "1"
to a typed property: = <Undefined variable $u> 3  ! TypeError Cannot assign null to property T::$p of type int
undefined for a typed property: = <Undefined variable $u>  ! TypeError Cannot assign null to property T::$p of type int
invokable object: = <Undefined variable $u> invoke ~I after null
invokable object, new: = <Undefined variable $u> invoke ~I after null
either of two: = <Undefined variable $n> <Undefined variable $u> in1 after ~1 null
or null: = in1 after ~1 ~2 null
in an arm: = in1 in1 ~2 after ~1 null
chained: = in1 ~1 ~2 after null
nested: = in1 in1 ~2 after ~1 null
both as operands: = <Undefined variable $u> <Undefined variable $v> 0
operand and undefined: = <Undefined variable $v> <Undefined variable $u> <Undefined variable $w> "1"
as a key: = <Undefined variable $u> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $v> {"":null}
spread undefined: = <Undefined variable $u> ~1  ! TypeError Only arrays and Traversables can be unpacked, null given
spread temporary: = in1 ~2 after ~1 null
first class callable of it: = dropped <Undefined variable $u> in1 ~1 after null
throws inside: = ~2 inside ~1 after null
finally: = in1 finally ~1 ~2 {"id":2}
hot loop: =  in1 in1 in1 in1 in1 ~1 x 4498500
hot loop, undefined at the end: = <Undefined variable $n> 2999
hot loop, callee gone at the end: = 1 in1 ~1  <Undefined variable $f>  ! Error Value of type null is not callable
--- a handler that throws
undefined callee: = <Undefined variable $f>  ! Exception E:Undefined variable $f
undefined callee, undefined argument: = <Undefined variable $f>  ! Exception E:Undefined variable $f
undefined callee, call as argument: = <Undefined variable $f>  ! Exception E:Undefined variable $f
null callee: =  ! Error Value of type null is not callable
int callee: =  ! Error Value of type int is not callable
undefined argument: = <Undefined variable $u> ~1  ! Exception E:Undefined variable $u
two undefined arguments: = <Undefined variable $u> ~1  ! Exception E:Undefined variable $u
undefined offset argument: = <Undefined variable $u> ~1  ! Exception E:Undefined variable $u
temporary argument: = in1 ~2 after ~1 null
temporary result: = ~1 after null
result in a condition: = ~1 then after null
result negated: = ~2 ~1 after null
result of a ternary: = ~1 after 1
result of ?:: = after ~1 null
result of ??: = ~1 after null
result in match: = ~1 after "d"
result in switch: = <Object of class D could not be converted to int> ~1  ! Exception E:Object of class D could not be converted to int
result in foreach: = body ~1 after null
result instanceof: = ~1 after true
result, element of it: = ~1 after 5
result, property of it: = ~1 after 1
replaced by its argument: = in1 ~1 after null
replaced by a later argument: = in1 ~1 after ~2 1
unset while it runs: = body ~1 after 1
assigned over with its result: = <Undefined variable $u> ~1  ! Exception E:Undefined variable $u
assigned over, compound: = <Undefined variable $u>  ! Exception E:Undefined variable $u
to a typed property: = <Undefined variable $u> 3  ! Exception E:Undefined variable $u
undefined for a typed property: = <Undefined variable $u>  ! Exception E:Undefined variable $u
invokable object: = <Undefined variable $u> ~I  ! Exception E:Undefined variable $u
invokable object, new: = <Undefined variable $u> ~I  ! Exception E:Undefined variable $u
either of two: = <Undefined variable $n> ~1  ! Exception E:Undefined variable $n
or null: = in1 after ~1 ~2 null
in an arm: = in1 in1 ~2 after ~1 null
chained: = in1 ~1 ~2 after null
nested: = in1 in1 ~2 after ~1 null
both as operands: = <Undefined variable $u>  ! Exception E:Undefined variable $u
operand and undefined: = <Undefined variable $v>  ! Exception E:Undefined variable $v
as a key: = <Undefined variable $u>  ! Exception E:Undefined variable $u
spread undefined: = <Undefined variable $u> ~1  ! TypeError Only arrays and Traversables can be unpacked, null given ! Exception E:Undefined variable $u
spread temporary: = in1 ~2 after ~1 null
first class callable of it: = dropped <Undefined variable $u> ~1  ! Exception E:Undefined variable $u
throws inside: = ~2 inside ~1 after null
finally: = in1 finally ~1 ~2 {"id":2}
hot loop: =  in1 in1 in1 in1 in1 ~1 x 4498500
hot loop, undefined at the end: = <Undefined variable $n>  ! Exception E:Undefined variable $n
hot loop, callee gone at the end: = 1 in1 ~1  <Undefined variable $f>  ! Exception E:Undefined variable $f
