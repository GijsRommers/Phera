--TEST--
A compound assignment to a property reads the value before the property, to an element after it
--FILE--
<?php
set_error_handler(function ($level, $message) {
    echo "<$message> ";
    return true;
});
#[AllowDynamicProperties]
class S
{
    public static $z;
    public static $o;
    public $p = 1;
    public $l = [];
    public function __get($name) { echo "get $name "; return 5; }
    public function __set($name, $value) { echo "set $name "; }
    public function t()
    {
        $this->p += $u1;
        $this->q .= $u2;
        $this->l['x'] .= $u3;
        $this->l[] .= $u4;
        self::$z .= $u5;
        self::$o->p |= $u6;
        echo "\n";
    }
}
S::$o = new S;
(new S)->t();
S::$o->nn .= $w1;
S::$o->l['a']['b'] .= $w2;
echo "\n";
$o = new stdClass;
$name = 'other';
$o->none |= $u;
$o->$name |= $u;
$o->a = ['k' => new stdClass];
$o->a['k']->none .= $u;
$o->a['n'] .= $u;
echo "\n";
$o = new S;
$v = 3;
$o->p += $v;
$o->p .= $o->p;
$o->l[$v] = $v;
$o->l[$v] += $v;
var_dump($o->p, $o->l);
--EXPECT--
<Undefined variable $u1> <Undefined variable $u2> get q set q <Undefined array key "x"> <Undefined variable $u3> <Undefined variable $u4> <Undefined variable $u5> <Undefined variable $u6> 
<Undefined variable $w1> get nn set nn <Undefined array key "a"> <Undefined array key "b"> <Undefined variable $w2> 
<Undefined variable $u> <Undefined property: stdClass::$none> <Undefined variable $u> <Undefined property: stdClass::$other> <Undefined variable $u> <Undefined property: stdClass::$none> <Undefined array key "n"> <Undefined variable $u> 
string(2) "44"
array(1) {
  [3]=>
  int(6)
}
