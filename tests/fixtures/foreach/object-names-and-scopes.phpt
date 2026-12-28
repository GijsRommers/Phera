--TEST--
foreach over an object: visible properties, their names, changes in the body
--FILE--
<?php
// foreach over an object: which properties a scope sees, their names, and
// what the body changes while the loop runs.
class Base {
    public $a = 1; protected $b = 'two'; private $c = [3]; public ?int $typed; public int $unset = 9;
    public function each() { foreach ($this as $k => $v) { echo gettype($k), ' ', $k, '=', json_encode($v), ' '; } echo "\n"; }
    public function values() { foreach ($this as $v) { echo json_encode($v), ' '; } echo "\n"; }
}
class Child extends Base {
    private $c = 'child'; protected $d = 4.5; public $e;
    public function own() { foreach ($this as $k => $v) { echo $k, '=', json_encode($v), ' '; } echo "\n"; }
}
#[AllowDynamicProperties] class Open { public $x = 1; protected $hidden = 'h'; public $y = 2;
    public function each() { foreach ($this as $k => $v) { echo "$k=$v "; } echo "\n"; } }
function outside($o) { foreach ($o as $k => $v) { echo $k, '=', json_encode($v), ' '; } echo "\n"; foreach ($o as $v) { echo json_encode($v), ' '; } echo "\n"; }
foreach ([new Base, new Child] as $o) { $o->each(); $o->values(); outside($o); unset($o->unset); $o->each(); outside($o); }
(new Child)->own();
$o = new Open; $o->z = 3; $o->{'0'} = 'zero'; $o->{'12'} = 'twelve'; outside($o); $o->each();
echo "-- changes in the body\n";
foreach ($o as $k => $v) { echo "$k=$v "; if ($k === 'x') { unset($o->y); $o->z = 'new'; $o->late = 1; } } echo "\n";
$o = new Open; foreach ($o as $k => $v) { echo "$k=$v "; $o->y = 'seen'; $o = null; if (!$o) { $o = new Open; } } echo "\n";
echo "-- targets that are references\n";
$o = new Open; $rk = null; $rv = null; $k = &$rk; $v = &$rv;
foreach ($o as $k => $v) { echo "$rk=$rv "; } echo "\n"; unset($k, $v);
$n = 5; $o->x = &$n; foreach ($o as $k => $v) { $n++; echo "$k=$v "; } echo "$n\n";
echo "-- old values are freed as the loop goes\n";
class D { public function __construct(public $n) {} public function __destruct() { echo "~{$this->n} "; } }
class Pair { public $p; public $q; public $r = 'end'; function __construct() { $this->p = new D('p'); $this->q = new D('q'); } }
$pair = new Pair; foreach ($pair as $k => $v) { echo $k, ' '; $pair->$k = null; } echo "\n";
foreach (new Pair as $v) { echo '. '; } echo "\n"; unset($v);
$many = new class { public $p0=0; public $p1=1; public $p2=2; public $p3=3; public $p4=4; public $p5=5; protected $p6=6; public $p7=7; public $p8=8; public $p9=9;
 public $q0=0; public $q1=1; public $q2=2; public $q3=3; public $q4=4; public $q5=5; private $q6=6; public $q7=7; public $q8=8; public $q9=9;
 public $r0=0; public $r1=1; public $r2=2; public $r3=3; public $r4=4; public $r5=5; private $r6=6; public $r7=7; public $r8=8; public $r9=9;
 public $s0=0; protected $s1=1; private $s2=2; public $s3=3; };
outside($many);
$break = 0; foreach ($many as $k => $v) { if ($v === 4) { $break++; break; } foreach ($many as $k2 => $v2) { if ($v2 > 2) continue 2; } } echo $break, $k, "\n";
--EXPECT--
string a=1 string b="two" string c=[3] string unset=9 
1 "two" [3] 9 
a=1 unset=9 
1 9 
string a=1 string b="two" string c=[3] 
a=1 
1 
string a=1 string b="two" string c=[3] string unset=9 string d=4.5 string e=null 
1 "two" [3] 9 4.5 null 
a=1 unset=9 e=null 
1 9 null 
string a=1 string b="two" string c=[3] string d=4.5 string e=null 
a=1 e=null 
1 null 
a=1 b="two" unset=9 c="child" d=4.5 e=null 
x=1 y=2 z=3 0="zero" 12="twelve" 
1 2 3 "zero" "twelve" 
x=1 hidden=h y=2 z=3 0=zero 12=twelve 
-- changes in the body
x=1 z=new 0=zero 12=twelve late=1 
x=1 y=seen 
-- targets that are references
x=1 y=2 
x=5 y=2 7
-- old values are freed as the loop goes
p ~p q ~q r 
. . . ~p ~q 
p0=0 p1=1 p2=2 p3=3 p4=4 p5=5 p7=7 p8=8 p9=9 q0=0 q1=1 q2=2 q3=3 q4=4 q5=5 q7=7 q8=8 q9=9 r0=0 r1=1 r2=2 r3=3 r4=4 r5=5 r7=7 r8=8 r9=9 s0=0 s3=3 
0 1 2 3 4 5 7 8 9 0 1 2 3 4 5 7 8 9 0 1 2 3 4 5 7 8 9 0 3 
1p4
