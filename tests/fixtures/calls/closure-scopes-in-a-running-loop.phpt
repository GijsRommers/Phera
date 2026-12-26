--TEST--
One closure body that a running loop calls in several class scopes
--FILE--
<?php
// scopes same body
class a_scopesbody{private $v=1;private static $s='As';private function p($x){return "a_scopesbody$x"; } function mk(){return function($x){return $this->v+$x; }; } function mk2(){return function($x){return $this->p($x).self::$s.static::class; }; }}
class b_scopesbody extends a_scopesbody{private $v=100;private static $s='Bs';private function p($x){return "b_scopesbody$x"; }}
class c_scopesbody{private $v=1000;private static $s='Cs';private function p($x){return "c_scopesbody$x"; }}
function run($fs,$n){$t=0;$u='';for($i=0;$i<$n;$i++){$f=$fs[$i%count($fs)];$r=$f($i);if(is_int($r))$t+=$r;else $u=md5($u.$r); }return [$t,$u]; }
$a=new a_scopesbody;$b=new b_scopesbody;$c=new c_scopesbody;
$f=$a->mk();$g=$a->mk2();
var_dump(run([$f],200));
var_dump(run([$f,Closure::bind($f,$b,b_scopesbody::class),Closure::bind($f,$c,c_scopesbody::class),Closure::bind($f,$b,a_scopesbody::class)],200));
var_dump(run([$g],200));
var_dump(run([$g,Closure::bind($g,$b,b_scopesbody::class),Closure::bind($g,$c,c_scopesbody::class),Closure::bind($g,$b,a_scopesbody::class)],200));
$x=Closure::bind($f,$b,b_scopesbody::class);$s=0;for($i=0;$i<100;$i++){$s+=$x($i); }var_dump($s);
$x=Closure::bind($f,$c,c_scopesbody::class);$s=0;for($i=0;$i<100;$i++){$s+=$x($i); }var_dump($s);
$s=0;for($i=0;$i<100;$i++){$s+=$f($i); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// unscoped and scoped static
class k_unscopedstatic{static function pub($x){return $x+1; } private static function priv($x){return $x*2; } protected static function prot($x){return $x*3; }}
class l_unscopedstatic extends k_unscopedstatic{static function pub($x){return $x+100; } private static function priv($x){return $x*200; }}
$f=function($x){return k_unscopedstatic::pub($x); };$g=function($x){return self::priv($x)+static::pub($x); };
function go_unscopedstatic($f,$n){$s=0;for($i=0;$i<$n;$i++){$s+=$f($i); }return $s; }
var_dump(go_unscopedstatic($f,60));foreach([k_unscopedstatic::class,l_unscopedstatic::class] as $c){var_dump(go_unscopedstatic(Closure::bind($f,null,$c),60));var_dump(go_unscopedstatic(Closure::bind($g,null,$c),60)); }
$h=fn($x)=>K::priv($x);foreach([k_unscopedstatic::class,l_unscopedstatic::class,null] as $c){try{var_dump(go_unscopedstatic($c?Closure::bind($h,null,$c):$h,60)); }catch(Error $e){echo $e->getMessage(),"\n"; }}
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// late static
class p_latestatic{static function mk(){return static function($x){return static::class.self::class.$x; }; } static function mk2(){return fn($x)=>new static; }}class q_latestatic extends p_latestatic{}
$a=p_latestatic::mk();$b=q_latestatic::mk();$c=p_latestatic::mk2();$d=q_latestatic::mk2();$s='';for($i=0;$i<40;$i++){$s=md5($s.$a($i).$b($i).get_class($c($i)).get_class($d($i))); }var_dump($s);
$s='';for($i=0;$i<40;$i++){$s=md5($s.$b($i)); }var_dump($s,$b(1),$a(1));
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// new self in closure
class p_newclosure{public $n=0;function __construct($n=0){$this->n=$n; } function mk(){return function($x){$o=new self($x);$q=new static($x);return $o->n+$q->n+strlen(get_class($q)); }; }}class QQQ extends p_newclosure{}
$f=(new p_newclosure)->mk();$g=(new QQQ)->mk();$s=0;for($i=0;$i<80;$i++){$s+=$f($i)*3+$g($i); }var_dump($s);
class r_newclosure{public $n=7; }$h=Closure::bind(function(){return (new self)->n; },null,r_newclosure::class);$s=0;for($i=0;$i<80;$i++){$s+=$h(); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// protected methods
class Pm{protected function p($x){return $x+1; } private $z=2; }class Pm2 extends Pm{protected function p($x){return $x+100; }}
$f=function($o,$x){return $o->p($x); };$in=Closure::bind($f,null,Pm::class);$s=0;$o=[new Pm,new Pm2];for($i=0;$i<60;$i++){$s+=$in($o[$i%2],$i); }var_dump($s);try{for($i=0;$i<3;$i++)$f($o[0],1); }catch(Error $e){echo $e->getMessage(),"\n"; }$s=0;for($i=0;$i<60;$i++){$s+=$in($o[$i%2],$i); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// this in unbound
class U{public $v=3; }$f=function($x){return $this->v+$x; };$b=Closure::bind($f,new U);$s=0;for($i=0;$i<30;$i++){$s+=$b($i); }var_dump($s);
try{for($i=0;$i<30;$i++){$s+=$f($i); }}catch(Error $e){echo $e->getMessage(),$i,"\n"; }$s=0;for($i=0;$i<30;$i++){$s+=$b($i); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// static closure this
class Sc{function a(){return static function(){return isset($this); }; } function b(){return static fn($x)=>$this; }}
$f=(new Sc)->a();for($i=0;$i<30;$i++){$r=$f(); }var_dump($r);$g=(new Sc)->b();try{for($i=0;$i<3;$i++)$g(1); }catch(Error $e){echo $e->getMessage(),"\n"; }
$h=function(){return isset($this); };for($i=0;$i<30;$i++){$r=$h(); }var_dump($r);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// types self
class s_typesself{function mk(){return function(self $a):static{return $a; }; } function mk2(){return function(self $a):self{return $a; }; }}class s2_typesself extends s_typesself{}
$f=(new s_typesself)->mk();$g=(new s_typesself)->mk2();$h=Closure::bind($g,new s2_typesself,s2_typesself::class);$a=new s_typesself;$b=new s2_typesself;
for($i=0;$i<40;$i++){$r=$f($i%2?$a:$b);$q=$g($i%2?$a:$b);$z=$h($b); }var_dump(get_class($r),get_class($q),get_class($z));
try{for($i=0;$i<40;$i++){$h($i<20?$b:$a); }}catch(TypeError $e){echo preg_replace('~/\S*\.php~','',$e->getMessage()),$i,"\n"; }
$k=Closure::bind($f,$b,s2_typesself::class);try{for($i=0;$i<40;$i++){$k($b); }echo "ok\n";$k2=Closure::bind($f,$b,s_typesself::class);$k2($a); }catch(TypeError $e){echo preg_replace('~/\S*\.php~','',$e->getMessage()),$i,"\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// this changes
class Tc{public $v=0;public $cb;function __construct(){$this->cb=function($x){$this->v+=$x;return $this; }; }function run($n){for($i=0;$i<$n;$i++){($this->cb)($i); }return $this->v; }function run2($n){$c=$this->cb;for($i=0;$i<$n;$i++){$r=$c($i); }return $r===$this; }}
$t=new Tc;var_dump($t->run(50),$t->run2(50),$t->v);unset($t->cb);try{$t->run(2); }catch(Error $e){echo $e->getMessage(),"\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
--EXPECTF--
array(2) {
  [0]=>
  int(20100)
  [1]=>
  string(0) ""
}
array(2) {
  [0]=>
  int(75000)
  [1]=>
  string(0) ""
}
array(2) {
  [0]=>
  int(0)
  [1]=>
  string(32) "b054770bd552bf9ac8a0f5d31f51c9e9"
}
array(2) {
  [0]=>
  int(0)
  [1]=>
  string(32) "66ab3faa2637c6cb0a2908a92ad434fe"
}
int(14950)
int(104950)
int(5050)
int(1830)
int(1830)
int(5370)
int(1830)
int(361770)
Class "K" not found
Class "K" not found
Class "K" not found
string(32) "5eac7fc8d989f2ea847b07967188e155"
string(32) "178c3941cb0c7aa7bdb1175d9185e39d"
string(25) "q_latestaticp_latestatic1"
string(25) "p_latestaticp_latestatic1"
int(28400)
int(560)
int(4800)
Call to protected method Pm::p() from global scope
int(4800)
int(525)
Using $this when not in object context0
int(525)
bool(false)
Using $this when not in object context
bool(false)
string(11) "s_typesself"
string(11) "s_typesself"
string(12) "s2_typesself"
s2_typesself::{closure:s_typesself::mk2():49}(): Argument #1 ($a) must be of type s2_typesself, s_typesself given, called in  on line 5220
ok
s_typesself::{closure:s_typesself::mk():49}(): Return value must be of type s2_typesself, s_typesself returned40
int(1225)
bool(true)
int(2450)

Warning: Undefined property: Tc::$cb in %s on line 56
Value of type null is not callable
