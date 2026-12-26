--TEST--
foreach over an object by value sees what the body changes
--FILE--
<?php
#[AllowDynamicProperties] class Base { private $hid = 'hid'; protected $pro = 'pro'; public $pub = 'pub'; private $same = 'base'; function baseWalk($o = null) { $s = []; foreach ($o ?? $this as $k => $v) $s[] = "$k=$v"; return implode(' ', $s); } }
class Kid extends Base { public $a = 1; public $b = 2; private $priv = 3; public int $un; public $c = 4; public $same = 'kid'; protected $pro = 'kidpro';
  function walk() { $s = []; foreach ($this as $k => $v) $s[] = "$k=$v"; return implode(' ', $s); }
  function values() { $s = []; foreach ($this as $v) $s[] = $v; return implode(' ', $s); }
  static function of($o) { $s = []; foreach ($o as $k => $v) $s[] = "$k=$v"; return implode(' ', $s); } }
class Sib extends Base { protected $pro = 'sibpro'; function see($o) { $s = []; foreach ($o as $k => $v) $s[] = "$k=$v"; return implode(' ', $s); } }
function w($n, $o, $f = null) { $s = []; $i = 0; foreach ($o as $k => $v) { $s[] = "$k=" . (is_scalar($v) ? $v : json_encode($v)); if (++$i > 40) break; if ($f) $f($o, $k, $i, $v); } echo "$n: ", implode(' ', $s), "\n"; }
w('outside', new Kid); echo (new Kid)->walk(), "\n", (new Kid)->values(), "\n", (new Kid)->baseWalk(), "\n", (new Base)->baseWalk(new Sib), "\n";
echo Closure::bind(function ($o) { $s = []; foreach ($o as $k => $v) $s[] = "$k=$v"; return implode(' ', $s); }, null, Kid::class)(new Kid), "\n";
w('init later', new Kid, function ($o, $k, $i) { if ($i == 1) $o->un = 9; });
w('unset later', new Kid, function ($o, $k, $i) { if ($i == 1) unset($o->b); });
w('unset self', new Kid, function ($o, $k, $i) { unset($o->$k); });
w('unset and set', new Kid, function ($o, $k, $i) { if ($i == 1) { unset($o->b); $o->b = 'back'; } });
w('changed', new Kid, function ($o, $k, $i) { if ($i == 1) { $o->c = 'changed'; } });
w('added', new Kid, function ($o, $k, $i) { if ($i <= 3) { $o->{"d$i"} = $i; } });
$s = (object)['x' => 1, 'y' => 2, 'z' => 3];
w('std add', clone $s, function ($o, $k, $i) { if ($i < 5) $o->{"n$i"} = $i; });
w('std unset', clone $s, function ($o, $k, $i) { if ($i == 1) unset($o->y); });
w('std clone written', $s, function ($o, $k, $i) { static $c; if ($i == 1) { $c = clone $o; $c->q = 1; unset($c->z); } });
w('std written after clone', clone $s, function ($o, $k, $i) { static $c; if ($i == 1) { $c = clone $o; $o->q = 1; unset($o->z); } });
$big = new stdClass; for ($i = 0; $i < 12; $i++) $big->{"p$i"} = $i;
w('holes', $big, function ($o, $k, $i) { if ($i == 8) { for ($j = 0; $j < 7; $j++) unset($o->{"p$j"}); $o->new = 'n'; } });
$q = new stdClass; $q->j0 = 0; w('queue', $q, function ($o, $k, $i) { unset($o->$k); if ($i < 30) $o->{"j$i"} = $i; });
w('ints', (object)[5 => 'a', 7 => 'b', 'x' => 'c'], function ($o, $k, $i) { if ($i == 1) var_dump($k); });
w('mangled', (object)(array)new Kid);
w('empty', new stdClass, fn() => 0);
$o = clone $s; $x = &$o->y; w('reference', $o, function ($o, $k, $i) use (&$x) { $x = "r$i"; }); unset($x);
function lost() { $o = (object)['a' => 1, 'b' => 2]; foreach ($o as $k => $v) { $o = null; echo "$k=$v "; } echo "\n"; } lost();
class D { public $a = 1; public $b = 2; public $n; function __destruct() { echo "[gone]"; } }
function dies() { foreach (new D as $k => $v) { echo "$k "; } echo "after\n"; foreach (new D as $k => $v) { echo "$k "; break; } echo "after\n"; foreach (new D as $k => $v) return; } dies(); echo "\n";
function inner() { $o = new D; $o->a = new D; foreach ($o as $k => $v) { if ($k == 'a') { $v = null; $o->a = null; echo "freed "; } echo "$k "; } echo "\n"; } inner(); echo "\n";
readonly class R { function __construct(public int $a, public int $b) {} } w('readonly', new R(1, 2));
enum E: string { case A = 'x'; } w('enum', E::A);
class H { public $a = 1; public $h { get => $this->a * 10; } public $z = 3; } w('hooked', new H, function ($o, $k) { if ($k == 'a') $o->a = 5; });
$l = (new ReflectionClass(Kid::class))->newLazyGhost(function ($o) { echo "init "; $o->a = 'lazy'; }); w('ghost', $l);
$l = (new ReflectionClass(Kid::class))->newLazyProxy(function ($o) { echo "init "; $k = new Kid; $k->a = 'real'; return $k; }); w('proxy', $l, function ($o, $k, $i) { if ($i == 1) $o->b = 'through'; });
w('exception', new Exception('e'), null); w('arrayobject', new ArrayObject([1, 2])); w('datetime', new DateTimeZone('UTC')); w('closure', fn() => 1);
function g($o) { foreach ($o as $k => $v) yield $k => $v; } $o = clone $s; $r = []; foreach (g($o) as $k => $v) { $r[] = "$k=$v"; if ($k == 'x') $o->late = 1; } echo implode(' ', $r), "\n";
$o = clone $s; foreach ($o as $k => $v) { foreach ($o as $k2 => $v2) { echo "$k$k2 "; if ($k2 == 'y') unset($o->z); } } echo "\n";
$o = clone $s; $ref = 0; $al = &$ref; foreach ($o as $k => $al) { } echo $ref, "\n";
$o = clone $s; $h = new stdClass; foreach ($o as $h->k => $h->v) { echo $h->k, $h->v, ' '; } echo "\n"; [$p] = [1]; foreach ((object)['m' => [1, 2], 'n' => [3, 4]] as [$p, $r]) echo $p + $r, ' '; echo "\n";
--EXPECT--
outside: pub=pub a=1 b=2 c=4 same=kid
pro=kidpro pub=pub a=1 b=2 priv=3 c=4 same=kid
kidpro pub 1 2 3 4 kid
hid=hid pro=kidpro pub=pub same=base a=1 b=2 c=4
hid=hid pro=sibpro pub=pub same=base
pro=kidpro pub=pub a=1 b=2 priv=3 c=4 same=kid
init later: pub=pub a=1 b=2 un=9 c=4 same=kid
unset later: pub=pub a=1 c=4 same=kid
unset self: pub=pub a=1 b=2 c=4 same=kid
unset and set: pub=pub a=1 b=back c=4 same=kid
changed: pub=pub a=1 b=2 c=changed same=kid
added: pub=pub a=1 b=2 c=4 same=kid d1=1 d2=2 d3=3
std add: x=1 y=2 z=3 n1=1 n2=2 n3=3 n4=4
std unset: x=1 z=3
std clone written: x=1 y=2 z=3
std written after clone: x=1 y=2 q=1
holes: p0=0 p1=1 p2=2 p3=3 p4=4 p5=5 p6=6 p7=7 p8=8 p9=9 p10=10 p11=11 new=n
queue: j0=0 j1=1 j2=2 j3=3 j4=4 j5=5 j6=6 j7=7 j8=8 j9=9 j10=10 j11=11 j12=12 j13=13 j14=14 j15=15 j16=16 j17=17 j18=18 j19=19 j20=20 j21=21 j22=22 j23=23 j24=24 j25=25 j26=26 j27=27 j28=28 j29=29
string(1) "5"
ints: 5=a 7=b x=c
mangled: hid=hid pro=kidpro pub=pub same=base a=1 b=2 priv=3 c=4 same=kid
empty: 
reference: x=1 y=r1 z=3
a=1 b=2 
a b n [gone]after
a [gone]after
[gone]
[gone]freed a b n 
[gone]
readonly: a=1 b=2
enum: name=A value=x
hooked: a=1 h=50 z=3
init ghost: pub=pub a=lazy b=2 c=4 same=kid
init proxy: pub=pub a=real b=through c=4 same=kid
exception: 
arrayobject: 0=1 1=2
datetime: 
closure: 
x=1 y=2 z=3 late=1
xx xy yx yy 
3
x1 y2 z3 
3 7 
