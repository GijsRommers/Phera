--TEST--
Closures of functions and methods, and objects with __invoke, called in a loop
--FILE--
<?php
// fcc
function dbl($x){$y=$x*2;return $y; }class m_fccfcc{private $k=3;function m($x){$y=$x*$this->k;return $y; }static function s($x){$y=$x+7;return $y; } private function pr($x){return $x-1; } function get(){return $this->pr(...); } static function late($x){return static::class.$x; } static function gl(){return static::late(...); }}class n_fccfcc extends m_fccfcc{}
$a=dbl(...);$m=new m_fccfcc;$b=$m->m(...);$c=m_fccfcc::s(...);$d=strlen(...);$e=$m->get();$l=n_fccfcc::gl();$l2=m_fccfcc::gl();$u=(new m_fccfcc)->m(...);
$s=0;$t='';for($i=0;$i<60;$i++){$s+=$a($i)+$b($i)+$c($i)+$d("x$i")+$e($i)+$u($i);$t=md5($t.$l($i).$l2($i)); }var_dump($s,$t);
$n=n_fccfcc::s(...);$s=0;for($i=0;$i<60;$i++){$s+=$n($i); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// fcc chain
$f=strtoupper(...);$g=$f(...);$h=function($x)use($g){return $g($x); };$k=$h(...);for($i=0;$i<30;$i++){$r=$k("a$i");$q=$h(...); }var_dump($r,$q('b'),$q==$h,$q===$h);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// magic fcc
class Mg{function __call($n,$a){return $n.implode(',',$a); }static function __callStatic($n,$a){return "s$n".implode(',',$a); }}
$a=(new Mg)->foo(...);$b=Mg::bar(...);for($i=0;$i<30;$i++){$r=$a($i,2).$b($i); }var_dump($r);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// invokable
class Iv{public $c=0;function __invoke($x,$y=1){$this->c+=$x;return $this->c+$y; }}class Iv2 extends Iv{function __invoke($x,$y=2){return parent::__invoke($x,$y)*2; }}
$o=new Iv;$p=new Iv2;$s=0;for($i=0;$i<50;$i++){$s+=$o($i)+$p($i)+$p($i,3); }var_dump($s,$o->c,$p->c);
class NoInv{}$q=new NoInv;try{for($i=0;$i<5;$i++){$q(1); }}catch(Error $e){echo $e->getMessage(),"\n"; }
$s=0;for($i=0;$i<50;$i++){$t=new Iv;$s+=$t($i); }var_dump($s);$r=&$o;for($i=0;$i<50;$i++){$s+=$r($i); }var_dump($s);
class Self1{public $o;function __invoke($n){global $z;$z=null;return $n+$this->o; }}$z=new Self1;$z->o=4;$zz=0;for($i=0;$i<3;$i++){if($z)$zz+=$z($i); }var_dump($zz,$z);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// strings arrays
function fa($x){return $x+1; }class Sa{static function st($x){return $x+2; } function in($x){return $x+3; }}
$c=['fa','Sa::st',['Sa','st'],[new Sa,'in'],'abs'];$s=0;for($i=0;$i<50;$i++){foreach($c as $f)$s+=$f($i); }var_dump($s);
$s=0;for($i=0;$i<50;$i++){$f=$c[$i%5];$s+=$f($i); }var_dump($s);
try{$f='nope';for($i=0;$i<3;$i++)$f(); }catch(Error $e){echo $e->getMessage(),"\n"; }
try{$f=5;for($i=0;$i<3;$i++)$f(); }catch(Error $e){echo $e->getMessage(),"\n"; }
try{$f=null;for($i=0;$i<3;$i++)$f(); }catch(Error $e){echo $e->getMessage(),"\n"; }
try{$f=[1,2];for($i=0;$i<3;$i++)$f(); }catch(Error $e){echo $e->getMessage(),"\n"; }
try{for($i=0;$i<3;$i++)$undef(); }catch(Error $e){echo $e->getMessage(),"\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// mixed callables
function two($x){$y=$x+2;return $y; }$n=3;$fs=[fn($x)=>$x+$n,function($x)use($n){$q=$x*$n;return $q; },two(...),strlen(...),'two',new class{function __invoke($x){return $x-1; }}];
$s=0;for($i=0;$i<120;$i++){$f=$fs[$i%6];$s+=$f($i); }var_dump($s);for($j=0;$j<6;$j++){$f=$fs[$j];$s=0;for($i=0;$i<100;$i++){$s+=$f($i); }var_dump($s); }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// pipeline
class Req{public $log=[]; }$mw=[];for($i=0;$i<5;$i++){$mw[]=function($r,$next)use($i){$r->log[]="in$i";$x=$next($r);$r->log[]="out$i";return $x; }; }
$core=function($r){$r->log[]='core';return $r; };$p=array_reduce(array_reverse($mw),fn($n,$m)=>fn($r)=>$m($r,$n),$core);for($i=0;$i<30;$i++){$r=$p(new Req); }echo implode(',',$r->log),"\n";
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// compose
$compose=fn(callable ...$f)=>fn($x)=>array_reduce($f,fn($a,$g)=>$g($a),$x);$c=$compose(fn($x)=>$x+1,fn($x)=>$x*2,strval(...),fn($s)=>"<$s>");for($i=0;$i<30;$i++){$r=$c($i); }var_dump($r);
$curry=fn($a)=>fn($b)=>fn($c)=>$a+$b*$c;$s=0;for($i=0;$i<50;$i++){$s+=$curry($i)(2)(3); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
--EXPECTF--
int(18230)
string(32) "6372a397c942f7e148289e912b4e86f8"
int(2190)
string(3) "A29"
string(1) "B"
bool(true)
bool(true)
string(13) "foo29,2sbar29"
int(185525)
int(1225)
int(2450)
Object of type NoInv is not callable
int(1275)
int(83400)
int(4)
NULL
int(6525)
int(1305)
Call to undefined function nope()
Value of type int is not callable
Value of type null is not callable
First array member is not a valid class name or object

Warning: Undefined variable $undef in %s on line 30
Value of type null is not callable
int(8421)
int(5250)
int(14850)
int(5150)
int(190)
int(5150)
int(4850)
in0,in1,in2,in3,in4,core,out4,out3,out2,out1,out0
string(4) "<60>"
int(1525)
