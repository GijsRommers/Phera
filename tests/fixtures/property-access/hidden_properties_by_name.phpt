--TEST--
Protected and private properties whose name is a value, from every scope
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message]"; return true; });
function short($v) { return str_replace(["\0", 'array'], ['~', ''], preg_replace(['/\s+/', '/#\d+/'], [' ', ''], var_export($v, true))); }
function state($o) { $r = []; foreach ((array) $o as $k => $v) $r[] = str_replace("\0", '~', $k) . '=' . json_encode($v); return implode(' ', $r); }
function attempt($do, $o) { try { echo short($do()); } catch (Throwable $e) { echo $e::class, ': ', $e->getMessage(); } echo ' | ', state($o), "\n"; }
trait Ops {
    function read($o, $n) { return $o->$n; }
    function coalesce($o, $n) { return $o->$n ?? 'none'; }
    function isset($o, $n) { return isset($o->$n); }
    function write($o, $n) { $o->$n = 'w'; return 1; }
    function concat($o, $n) { $o->$n .= 'x'; return 1; }
    function setdim($o, $n) { $o->$n['k'] = 1; return 1; }
    function unset($o, $n) { unset($o->$n); return 1; }
    function this_read($n) { return $this->$n; }
    function this_coalesce($n) { return $this->$n ?? 'none'; }
    function this_isset($n) { return isset($this->$n); }
    function this_write($n) { $this->$n = 'w'; return 1; }
    function this_concat($n) { $this->$n .= 'x'; return 1; }
    function this_setdim($n) { $this->$n['k'] = 1; return 1; }
    function this_unset($n) { unset($this->$n); return 1; }
}
function do_read($o, $n) { return $o->$n; }
function do_coalesce($o, $n) { return $o->$n ?? 'none'; }
function do_isset($o, $n) { return isset($o->$n); }
function do_write($o, $n) { $o->$n = 'w'; return 1; }
function do_concat($o, $n) { $o->$n .= 'x'; return 1; }
function do_setdim($o, $n) { $o->$n['k'] = 1; return 1; }
function do_unset($o, $n) { unset($o->$n); return 1; }
class A { use Ops; public $pub = 'A.pub'; protected $pro = 'A.pro'; private $pri = 'A.pri'; protected int $num = 1; private $list = ['k' => 'A.list']; }
class B extends A { private $pri = 'B.pri'; }
class C extends B { public $pro = 'C.pro'; }
#[AllowDynamicProperties] class D extends A { }
#[AllowDynamicProperties] class E extends A { public $pri = 'E.pri'; }
class F extends A { function __get($n) { return "get $n"; } function __set($n, $v) { echo "(set $n)"; } function __isset($n) { echo "(isset $n)"; return true; } }
#[AllowDynamicProperties] class P { public $a = 1; public $pub = 'P.pub'; }
class Other { use Ops; }
foreach (['A', 'B', 'C', 'D', 'F'] as $class) foreach (['pro', 'pri', 'none'] as $name) foreach (['read', 'coalesce', 'isset', 'write', 'concat', 'setdim', 'unset'] as $op) {
    $lines = [];
    foreach (['', 'this', 'A', 'B', 'Other'] as $scope) {
        // The second run of the same code finds what the first one looked up.
        $seen = [];
        for ($run = 0; $run < 2; $run++) {
            $o = new $class;
            ob_start();
            if ($scope === '') attempt(fn() => ('do_' . $op)($o, $name), $o);
            elseif ($scope === 'this') { if ($o instanceof A) attempt(fn() => $o->{"this_$op"}($name), $o); }
            else { $s = new $scope; attempt(fn() => $s->$op($o, $name), $o); }
            $seen[ob_get_clean()] = 1;
        }
        $lines[implode('AGAIN ', array_keys($seen))][] = $scope ?: 'outside';
    }
    foreach ($lines as $line => $where) if ($line !== '') echo "$class \$$name $op from ", implode(',', $where), ": $line";
}
--EXPECT--
A $pro read from outside,Other: Error: Cannot access protected property A::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro read from this,A,B: 'A.pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro coalesce from outside,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro coalesce from this,A,B: 'A.pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro isset from outside,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro isset from this,A,B: true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro write from outside,Other: Error: Cannot access protected property A::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro write from this,A,B: 1 | pub="A.pub" ~*~pro="w" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro concat from outside,Other: Error: Cannot access protected property A::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro concat from this,A,B: 1 | pub="A.pub" ~*~pro="A.prox" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro setdim from outside,Other: Error: Cannot access protected property A::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro unset from outside,Other: Error: Cannot access protected property A::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pro unset from this,A,B: 1 | pub="A.pub" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri read from outside,Other: Error: Cannot access private property A::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri read from this,A,B: 'A.pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri coalesce from outside,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri coalesce from this,A,B: 'A.pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri isset from outside,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri isset from this,A,B: true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri write from outside,Other: Error: Cannot access private property A::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri write from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="w" ~*~num=1 ~A~list={"k":"A.list"}
A $pri concat from outside,Other: Error: Cannot access private property A::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri concat from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.prix" ~*~num=1 ~A~list={"k":"A.list"}
A $pri setdim from outside,Other: Error: Cannot access private property A::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri unset from outside,Other: Error: Cannot access private property A::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $pri unset from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~*~num=1 ~A~list={"k":"A.list"}
A $none read from outside,this,A,B,Other: [Undefined property: A::$none]NULL | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $none coalesce from outside,this,A,B,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $none isset from outside,this,A,B,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
A $none write from outside,this,A,B,Other: [Creation of dynamic property A::$none is deprecated]1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} none="w"
A $none concat from outside,this,A,B,Other: [Creation of dynamic property A::$none is deprecated][Undefined property: A::$none]1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} none="x"
A $none setdim from outside,this,A,B,Other: [Creation of dynamic property A::$none is deprecated]1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} none={"k":1}
A $none unset from outside,this,A,B,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
B $pro read from outside,Other: Error: Cannot access protected property B::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro read from this,A,B: 'A.pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro coalesce from outside,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro coalesce from this,A,B: 'A.pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro isset from outside,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro isset from this,A,B: true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro write from outside,Other: Error: Cannot access protected property B::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro write from this,A,B: 1 | pub="A.pub" ~*~pro="w" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro concat from outside,Other: Error: Cannot access protected property B::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro concat from this,A,B: 1 | pub="A.pub" ~*~pro="A.prox" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro setdim from outside,Other: Error: Cannot access protected property B::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro unset from outside,Other: Error: Cannot access protected property B::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pro unset from this,A,B: 1 | pub="A.pub" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri read from outside,Other: Error: Cannot access private property B::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri read from this,A,B: 'A.pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri coalesce from outside,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri coalesce from this,A,B: 'A.pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri isset from outside,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri isset from this,A,B: true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri write from outside,Other: Error: Cannot access private property B::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri write from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="w" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri concat from outside,Other: Error: Cannot access private property B::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri concat from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.prix" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri setdim from outside,Other: Error: Cannot access private property B::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri unset from outside,Other: Error: Cannot access private property B::$pri | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $pri unset from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $none read from outside,this,A,B,Other: [Undefined property: B::$none]NULL | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $none coalesce from outside,this,A,B,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $none isset from outside,this,A,B,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
B $none write from outside,this,A,B,Other: [Creation of dynamic property B::$none is deprecated]1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" none="w"
B $none concat from outside,this,A,B,Other: [Creation of dynamic property B::$none is deprecated][Undefined property: B::$none]1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" none="x"
B $none setdim from outside,this,A,B,Other: [Creation of dynamic property B::$none is deprecated]1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" none={"k":1}
B $none unset from outside,this,A,B,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pro read from outside,this,A,B,Other: 'C.pro' | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pro coalesce from outside,this,A,B,Other: 'C.pro' | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pro isset from outside,this,A,B,Other: true | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pro write from outside,this,A,B,Other: 1 | pub="A.pub" pro="w" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pro concat from outside,this,A,B,Other: 1 | pub="A.pub" pro="C.prox" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pro setdim from outside,this,A,B,Other: TypeError: Cannot access offset of type string on string | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pro unset from outside,this,A,B,Other: 1 | pub="A.pub" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri read from outside,Other: [Undefined property: C::$pri]NULL | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri read from this,A,B: 'A.pri' | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri coalesce from outside,Other: 'none' | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri coalesce from this,A,B: 'A.pri' | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri isset from outside,Other: false | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri isset from this,A,B: true | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri write from outside,Other: [Creation of dynamic property C::$pri is deprecated]1 | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" pri="w"
C $pri write from this,A,B: 1 | pub="A.pub" pro="C.pro" ~A~pri="w" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri concat from outside,Other: [Creation of dynamic property C::$pri is deprecated][Undefined property: C::$pri]1 | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" pri="x"
C $pri concat from this,A,B: 1 | pub="A.pub" pro="C.pro" ~A~pri="A.prix" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri setdim from outside,Other: [Creation of dynamic property C::$pri is deprecated]1 | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" pri={"k":1}
C $pri setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri unset from outside,Other: 1 | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $pri unset from this,A,B: 1 | pub="A.pub" pro="C.pro" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $none read from outside,this,A,B,Other: [Undefined property: C::$none]NULL | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $none coalesce from outside,this,A,B,Other: 'none' | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $none isset from outside,this,A,B,Other: false | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
C $none write from outside,this,A,B,Other: [Creation of dynamic property C::$none is deprecated]1 | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" none="w"
C $none concat from outside,this,A,B,Other: [Creation of dynamic property C::$none is deprecated][Undefined property: C::$none]1 | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" none="x"
C $none setdim from outside,this,A,B,Other: [Creation of dynamic property C::$none is deprecated]1 | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri" none={"k":1}
C $none unset from outside,this,A,B,Other: 1 | pub="A.pub" pro="C.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} ~B~pri="B.pri"
D $pro read from outside,Other: Error: Cannot access protected property D::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro read from this,A,B: 'A.pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro coalesce from outside,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro coalesce from this,A,B: 'A.pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro isset from outside,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro isset from this,A,B: true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro write from outside,Other: Error: Cannot access protected property D::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro write from this,A,B: 1 | pub="A.pub" ~*~pro="w" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro concat from outside,Other: Error: Cannot access protected property D::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro concat from this,A,B: 1 | pub="A.pub" ~*~pro="A.prox" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro setdim from outside,Other: Error: Cannot access protected property D::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro unset from outside,Other: Error: Cannot access protected property D::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pro unset from this,A,B: 1 | pub="A.pub" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri read from outside,Other: [Undefined property: D::$pri]NULL | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri read from this,A,B: 'A.pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri coalesce from outside,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri coalesce from this,A,B: 'A.pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri isset from outside,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri isset from this,A,B: true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri write from outside,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} pri="w"
D $pri write from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="w" ~*~num=1 ~A~list={"k":"A.list"}
D $pri concat from outside,Other: [Undefined property: D::$pri]1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} pri="x"
D $pri concat from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.prix" ~*~num=1 ~A~list={"k":"A.list"}
D $pri setdim from outside,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} pri={"k":1}
D $pri setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri unset from outside,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $pri unset from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~*~num=1 ~A~list={"k":"A.list"}
D $none read from outside,this,A,B,Other: [Undefined property: D::$none]NULL | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $none coalesce from outside,this,A,B,Other: 'none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $none isset from outside,this,A,B,Other: false | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
D $none write from outside,this,A,B,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} none="w"
D $none concat from outside,this,A,B,Other: [Undefined property: D::$none]1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} none="x"
D $none setdim from outside,this,A,B,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"} none={"k":1}
D $none unset from outside,this,A,B,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro read from outside,Other: 'get pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro read from this,A,B: 'A.pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro coalesce from outside,Other: (isset pro)'get pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro coalesce from this,A,B: 'A.pro' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro isset from outside,Other: (isset pro)true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro isset from this,A,B: true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro write from outside,Other: (set pro)1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro write from this,A,B: 1 | pub="A.pub" ~*~pro="w" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro concat from outside,Other: (set pro)1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro concat from this,A,B: 1 | pub="A.pub" ~*~pro="A.prox" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro setdim from outside,Other: [Indirect modification of overloaded property F::$pro has no effect]TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro unset from outside,Other: Error: Cannot access protected property F::$pro | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pro unset from this,A,B: 1 | pub="A.pub" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri read from outside,Other: 'get pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri read from this,A,B: 'A.pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri coalesce from outside,Other: (isset pri)'get pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri coalesce from this,A,B: 'A.pri' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri isset from outside,Other: (isset pri)true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri isset from this,A,B: true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri write from outside,Other: (set pri)1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri write from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="w" ~*~num=1 ~A~list={"k":"A.list"}
F $pri concat from outside,Other: (set pri)1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri concat from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.prix" ~*~num=1 ~A~list={"k":"A.list"}
F $pri setdim from outside,Other: [Indirect modification of overloaded property F::$pri has no effect]TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri setdim from this,A,B: TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri unset from outside,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $pri unset from this,A,B: 1 | pub="A.pub" ~*~pro="A.pro" ~*~num=1 ~A~list={"k":"A.list"}
F $none read from outside,this,A,B,Other: 'get none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $none coalesce from outside,this,A,B,Other: (isset none)'get none' | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $none isset from outside,this,A,B,Other: (isset none)true | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $none write from outside,this,A,B,Other: (set none)1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $none concat from outside,this,A,B,Other: (set none)1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $none setdim from outside,this,A,B,Other: [Indirect modification of overloaded property F::$none has no effect]TypeError: Cannot access offset of type string on string | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
F $none unset from outside,this,A,B,Other: 1 | pub="A.pub" ~*~pro="A.pro" ~A~pri="A.pri" ~*~num=1 ~A~list={"k":"A.list"}
