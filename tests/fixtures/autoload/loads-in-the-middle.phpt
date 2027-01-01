--TEST--
A class that is loaded in the middle of an expression: each operand is evaluated once
--FILE--
<?php
function say($value) { echo $value, ' '; return $value; }
spl_autoload_register(function ($name) {
    echo "<$name> ";
    eval("class $name { const C = 1; public static \$list = ['a' => 1]; public static \$n = 1; public \$args; function __construct(...\$args) { \$this->args = \$args; } static function f(...\$args) { return array_sum(\$args); } }");
});
function line() { echo "\n"; }
$a = [];
$a[say('key')] = new A1(say(1), new A2(say(2)), say(3)); echo json_encode($a); line();
echo say('x') . A3::C . say('y') . A4::f(say(4), A5::C, say(5)); line();
A6::$n += say(6); echo A6::$n; line();
A7::$list[say('b')] = say(7); echo json_encode(A7::$list); line();
A8::$list['a']++; echo json_encode(A8::$list); line();
$r = &A9::$list['new']; $r = 5; echo json_encode(A9::$list); line();
echo isset(A10::$list['a']) ? 'set' : 'not', ' ', A11::$list['none'] ?? 'default', ' ', empty(A12::$n) ? 'empty' : 'full'; line();
unset(A13::$list['a']); echo json_encode(A13::$list); line();
echo say(true) && A14::C ? 'yes' : 'no', ' ', say(0) || A15::C ? 'yes' : 'no'; line();
foreach (A16::$list as $k => $v) echo $k, $v, A17::C; line();
echo match (1) { say(0) => 'no', A18::C => 'matched', default => 'default' }; line();
function takes($a, $b = A19::C, ...$rest) { return json_encode(func_get_args()) . $b; }
echo takes(say(1)), takes(...[say(1), A20::C, new A21]), takes(b: A22::C, a: say(9)); line();
echo json_encode([say(1), 'k' => A23::C, ...[A24::C, say(2)]]); line();
$o = new class { public $p; function __get($n) { return A25::C; } function __toString() { return (string) A26::C; } };
echo $o->magic, "$o", $o->p = A27::C; line();
static fn () => A28::C;
echo (function () { static $s = A29::C; return $s + A30::$n; })(); line();
var_dump(new A31(1)); $x = new A32; var_dump(spl_object_id($x)); unset($x); var_dump(new A33);
switch (say(1)) { case A34::C: echo "case\n"; }
echo (A35::f(...))(1, 2), A36::f(...[1, 2]), [new A37, 'f'](3), (clone new A38)->args[0] ?? 'none'; line();
throw_it();
function throw_it() { try { throw new (say('Exception'))(A39::C); } catch (Exception $e) { echo $e->getMessage(), "\n"; } }
for ($i = 0; $i < 3; $i++) { $name = "Loop$i"; echo $name::C + $i; } line();
--EXPECT--
key <A1> 1 <A2> 2 3 {"key":{"args":[1,{"args":[2]},3]}}
x <A3> y <A4> 4 <A5> 5 x1y10
6 <A6> 7
b 7 <A7> {"a":1,"b":7}
<A8> {"a":2}
<A9> {"a":1,"new":5}
<A10> set <A11> default <A12> full
<A13> []
1 <A14> yes 0 <A15> yes
<A16> a1<A17> 1
0 <A18> matched
1 <A19> [1]11 <A20> <A21> [1,1,{"args":[]}]1<A22> 9 [9,1]1
1 <A23> <A24> 2 {"0":1,"k":1,"1":1,"2":2}
<A25> 1<A26> 1<A27> 1
<A29> <A30> 2
<A31> object(A31)#5 (1) {
  ["args"]=>
  array(1) {
    [0]=>
    int(1)
  }
}
<A32> int(5)
<A33> object(A33)#5 (1) {
  ["args"]=>
  array(0) {
  }
}
1 <A34> case
<A35> 3<A36> 3<A37> 3<A38> none
Exception <A39> 1
<Loop0> 1<Loop1> 2<Loop2> 3
