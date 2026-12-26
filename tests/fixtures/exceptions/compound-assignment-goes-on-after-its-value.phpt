--TEST--
A handler that throws for the value of a compound assignment to a property does not end the assignment
--FILE--
<?php
set_error_handler(function ($level, $message) {
    global $pattern;
    echo "<$message> ";
    if ($pattern !== '' && str_contains($message, $pattern)) {
        throw new Exception("E:$message");
    }
    return true;
});
#[AllowDynamicProperties]
class D
{
    public $p = 1;
    public $s;
    public $l = [];
    public int $i = 3;
    public static $z = 2;
}
function run($code)
{
    global $pattern;
    foreach (['', '$u', 'ropert'] as $pattern) {
        echo "$code $pattern: ";
        $o = new D;
        $o->s = new D;
        $n = 'none';
        $k = ['o' => $o];
        try {
            eval("$code;");
        } catch (Throwable $e) {
            while ($e) {
                echo get_class($e), ' ', $e->getMessage(), ' < ';
                $e = $e->getPrevious();
            }
        }
        echo json_encode($o), json_encode(D::$z), "\n";
    }
}
foreach ([
    '$o->p .= $u', '$o->p += $u', '$o->p %= $u', '$o->none .= $u', '$o->$n .= $u', '$o->i .= $u', '$o->i += $u',
    '$o->s->p .= $u', '$o->s->none |= $u', '$o->s->s->p .= $u', '$o->none->p .= $u', '$o->p->q .= $u',
    '$o->l["a"] .= $u', '$x->p .= $u', '$x->s->p .= $u', '$k["o"]->p .= $u', '$k[$n]->p .= $u',
    '$y = $o->p .= $u', 'D::$z .= $u', 'D::$nope .= $u',
] as $code) {
    run($code);
}
--EXPECT--
$o->p .= $u : <Undefined variable $u> {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p .= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p .= $u ropert: <Undefined variable $u> {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p += $u : <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p += $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p += $u ropert: <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p %= $u : <Undefined variable $u> DivisionByZeroError Modulo by zero < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p %= $u $u: <Undefined variable $u> DivisionByZeroError Modulo by zero < Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p %= $u ropert: <Undefined variable $u> DivisionByZeroError Modulo by zero < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->none .= $u : <Undefined variable $u> <Undefined property: D::$none> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":""}2
$o->none .= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":""}2
$o->none .= $u ropert: <Undefined variable $u> <Undefined property: D::$none> Exception E:Undefined property: D::$none < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":""}2
$o->$n .= $u : <Undefined variable $u> <Undefined property: D::$none> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":""}2
$o->$n .= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":""}2
$o->$n .= $u ropert: <Undefined variable $u> <Undefined property: D::$none> Exception E:Undefined property: D::$none < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":""}2
$o->i .= $u : <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->i .= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->i .= $u ropert: <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->i += $u : <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->i += $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->i += $u ropert: <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->s->p .= $u : <Undefined variable $u> {"p":1,"s":{"p":"1","s":null,"l":[],"i":3},"l":[],"i":3}2
$o->s->p .= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":"1","s":null,"l":[],"i":3},"l":[],"i":3}2
$o->s->p .= $u ropert: <Undefined variable $u> {"p":1,"s":{"p":"1","s":null,"l":[],"i":3},"l":[],"i":3}2
$o->s->none |= $u : <Undefined variable $u> <Undefined property: D::$none> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3,"none":0},"l":[],"i":3}2
$o->s->none |= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3,"none":0},"l":[],"i":3}2
$o->s->none |= $u ropert: <Undefined variable $u> <Undefined property: D::$none> Exception E:Undefined property: D::$none < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3,"none":0},"l":[],"i":3}2
$o->s->s->p .= $u : <Undefined variable $u> Error Attempt to assign property "p" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->s->s->p .= $u $u: <Undefined variable $u> Error Attempt to assign property "p" on null < Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->s->s->p .= $u ropert: <Undefined variable $u> Error Attempt to assign property "p" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->none->p .= $u : <Undefined property: D::$none> <Undefined variable $u> Error Attempt to assign property "p" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":null}2
$o->none->p .= $u $u: <Undefined property: D::$none> <Undefined variable $u> Error Attempt to assign property "p" on null < Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":null}2
$o->none->p .= $u ropert: <Undefined property: D::$none> Exception E:Undefined property: D::$none < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3,"none":null}2
$o->p->q .= $u : <Undefined variable $u> Error Attempt to assign property "q" on int < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p->q .= $u $u: <Undefined variable $u> Error Attempt to assign property "q" on int < Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->p->q .= $u ropert: <Undefined variable $u> Error Attempt to assign property "q" on int < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$o->l["a"] .= $u : <Undefined array key "a"> <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":{"a":""},"i":3}2
$o->l["a"] .= $u $u: <Undefined array key "a"> <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":{"a":""},"i":3}2
$o->l["a"] .= $u ropert: <Undefined array key "a"> <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":{"a":""},"i":3}2
$x->p .= $u : <Undefined variable $u> <Undefined variable $x> Error Attempt to assign property "p" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$x->p .= $u $u: <Undefined variable $u> Error Attempt to assign property "p" on null < Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$x->p .= $u ropert: <Undefined variable $u> <Undefined variable $x> Error Attempt to assign property "p" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$x->s->p .= $u : <Undefined variable $x> Error Attempt to modify property "s" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$x->s->p .= $u $u: <Undefined variable $x> Error Attempt to modify property "s" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$x->s->p .= $u ropert: <Undefined variable $x> Error Attempt to modify property "s" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$k["o"]->p .= $u : <Undefined variable $u> {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$k["o"]->p .= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$k["o"]->p .= $u ropert: <Undefined variable $u> {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$k[$n]->p .= $u : <Undefined array key "none"> <Undefined variable $u> Error Attempt to assign property "p" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$k[$n]->p .= $u $u: <Undefined array key "none"> <Undefined variable $u> Error Attempt to assign property "p" on null < Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$k[$n]->p .= $u ropert: <Undefined array key "none"> <Undefined variable $u> Error Attempt to assign property "p" on null < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$y = $o->p .= $u : <Undefined variable $u> {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$y = $o->p .= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
$y = $o->p .= $u ropert: <Undefined variable $u> {"p":"1","s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}2
D::$z .= $u : <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}"2"
D::$z .= $u $u: <Undefined variable $u> Exception E:Undefined variable $u < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}"2"
D::$z .= $u ropert: <Undefined variable $u> {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}"2"
D::$nope .= $u : Error Access to undeclared static property D::$nope < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}"2"
D::$nope .= $u $u: Error Access to undeclared static property D::$nope < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}"2"
D::$nope .= $u ropert: Error Access to undeclared static property D::$nope < {"p":1,"s":{"p":1,"s":null,"l":[],"i":3},"l":[],"i":3}"2"
