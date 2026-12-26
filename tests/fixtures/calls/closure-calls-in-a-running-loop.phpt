--TEST--
Arguments, captures and results of closures that a running loop calls
--FILE--
<?php
// literal arguments
$n=100;$fs=[fn($a,$b)=>$a-$b,function($a,$b){return $a*$b; },fn($a,$b)=>$b-$n,fn($a,$b,$c)=>$a-$c,fn($a,$b)=>$a,fn($a,$b)=>$b];
foreach($fs as $k=>$f){if($k==3){$r=[$f(9,8,7),$f(1,$n,3),$f($n,2,3)]; }else{$r=[$f(5,3),$f($k,3),$f(4,$k),$f(-1,-2),$f($k+1,$k+2),$f("6",2),$f(2.5,1),$f($n,7)]; }echo json_encode($r),"\n"; }
for($i=0;$i<30;$i++){$s=[];foreach([0,1,2,4,5] as $k){$f=$fs[$k];$s[]=$f(5,3);$s[]=$f($i,3);$s[]=$f(7,$i); }$q=$fs[3](1,2,3).$fs[0](8,1); }echo json_encode($s),$q,(function($a,$b){return $a-$b; })(5,3),"\n";
$t=function(int $a,float $b){return $a-$b; };foreach([1,2] as $x){var_dump($t(9,4),$t($x,1)); }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// capture leaf
$n=5;$add=fn($x)=>$x+$n;$ret=fn($x)=>$n;$mul=function($x,$y)use($n){return $y*$n; };$sub=function($x)use($n){return $n-$x; };
$s=0;for($i=0;$i<50;$i++){$s+=$add($i)+$ret($i)+$mul($i,2)+$sub($i); }var_dump($s);
$big=PHP_INT_MAX-20;$ov=fn($x)=>$x+$big;for($i=0;$i<40;$i++){$r=$ov($i); }var_dump($r);
$fl=1.5;$g=fn($x)=>$x+$fl;for($i=0;$i<40;$i++){$r=$g($i); }var_dump($r);
$st='7';$h=fn($x)=>$x+$st;for($i=0;$i<40;$i++){$r=$h($i); }var_dump($r);
$arr=[1];$k=fn($x)=>$arr;for($i=0;$i<40;$i++){$r=$k($i);$r[]=$i; }var_dump(count($r));
$str='abc';$k=fn()=>$str;for($i=0;$i<40;$i++){$r=$k();$r.=$i; }var_dump($r);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// captures
$i0=5;$fl=1.5;$b=true;$n=null;$s='str';$a=[1,2,[3]];$o=(object)['p'=>4];$i1=7;
$f=function($x,$y=3)use($i0,$fl,$b,$n,$s,$a,$o,$i1){$t=$x+$y+$i0+$fl+$i1;if($b)$t++;if($n===null)$t++;$t+=strlen($s);$t+=$a[2][0];$t+=$o->p;$a[]=$t;$s.='q';$i0++;return $t+count($a)+strlen($s)+$i0; };
$r=0;for($i=0;$i<60;$i++){$r+=$f($i);$r+=$f($i,$i); }var_dump($r,$a,$s,$i0);$o->p=100;var_dump($f(1));
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// capture undefined
function go_captureundefined($n){$f=fn($x)=>$x+($nope??5);$s=0;for($i=0;$i<$n;$i++){$s+=$f($i); }return $s; }var_dump(go_captureundefined(40));
$g=fn($x)=>$undef;for($i=0;$i<3;$i++){var_dump($g(1)); }
$h=function($x)use($missing){return $missing; };for($i=0;$i<3;$i++){var_dump($h(1)); }
$k=fn()=>isset($later);$later=1;for($i=0;$i<40;$i++){$r=$k(); }var_dump($r);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// arg counts
$f=function($a,$b=10,...$r){return $a+$b+count($r); };$g=function($a,$b=10){$x=$a+$b;return $x; };$z=function(){return func_num_args(); };$n=function($a){$q=$a;return $q; };
$s=0;for($i=0;$i<50;$i++){$s+=$f($i)+$f($i,1)+$f($i,1,2,3)+$g($i)+$g($i,3)+$z()+$z(1,2)+$n($i,5,6); }var_dump($s);
try{for($i=0;$i<50;$i++){if($i<40)$n($i);else $n(); }}catch(ArgumentCountError $e){echo preg_replace('~/\S*\.php~','',$e->getMessage()),$i,"\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// typed
$f=function(int $a,float $b):int|float{$x=$a+$b;return $x; };$s=0;for($i=0;$i<40;$i++){$s+=$f($i,$i); }var_dump($s);
$g=fn(int $a):float=>$a;for($i=0;$i<40;$i++){$r=$g($i); }var_dump($r);
$h=function(?string $a):string{return $a; };try{for($i=0;$i<40;$i++){$r=$h($i<30?'x':null); }}catch(TypeError $e){echo preg_replace('~/\S*\.php~','',$e->getMessage()),$i,"\n"; }
try{for($i=0;$i<40;$i++){$r=$f($i<30?$i:'zz',1); }}catch(TypeError $e){echo preg_replace('~/\S*\.php~','',$e->getMessage()),$i,"\n"; }
for($i=0;$i<40;$i++){$r=$f($i<30?$i:'12',1); }var_dump($r);
for($i=0;$i<40;$i++){$r=$f($i<30?$i:12.0,1); }var_dump($r);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// return modes
$v=function($x):void{$y=$x; };$n=function($x):?int{return $x>5?null:$x; };$b=fn($x):bool=>$x>3;$s=0;for($i=0;$i<40;$i++){if($v($i)===null)$s++;$s+=$n($i)??1;if($b($i))$s++; }var_dump($s);
$nr=function($x):int{if($x>30)return "a";return $x; };try{for($i=0;$i<40;$i++)$nr($i); }catch(TypeError $e){echo preg_replace('~/\S*\.php~','',$e->getMessage()),$i,"\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// args temporaries
$f=function($a,$b){$z=$a.$b;return $z; };$s='';$k=1;for($i=0;$i<40;$i++){$s=md5($s.$f($i+1,$i*2).$f("a$i",[$i][0]).$f($i,$k).$f($k,$k=$i).$f($i%2?'x':'y',-$i)); }var_dump($s,$k);
$g=fn($a,$b)=>$a-$b;$i=0;$t=0;while($i<40){$t+=$g($i++,$i);$t+=$g($i,++$i); }var_dump($t);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// result replaces callee
function add_resultcallee($n){return function($x)use($n){return function($y)use($n,$x){$z=$n+$x+$y;return $z; }; }; }
$s=0;for($i=0;$i<60;$i++){$f=add_resultcallee($i);$f=$f(2);$f=$f(3);$s+=$f; }var_dump($s);
$f=function($x)use(&$f){$y=$x+1;return $y; };$g=$f;for($i=0;$i<5;$i++){$h=$g;$h=$h($i); }var_dump($h);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// many args
$f=function($a,$b,$c,$d,$e,$g,$h,$i,$j,$k,$l,$m,$n=1,$o=2)use(&$q){$z=$a+$b+$c+$d+$e+$g+$h+$i+$j+$k+$l+$m+$n+$o;return $z; };$s=0;for($i=0;$i<40;$i++){$s+=$f($i,1,2,3,4,5,6,7,8,9,10,11);$s+=$f($i,1,2,3,4,5,6,7,8,9,10,11,12,13); }var_dump($s);
$v=[];for($i=0;$i<70;$i++)$v[]="\$v$i";$src='return function($x)use('.implode(',',$v).'){return $x+$v69; };';for($i=0;$i<70;$i++)${"v$i"}=$i;$g=eval($src);$s=0;for($i=0;$i<40;$i++){$s+=$g($i); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// statics
$mk=function(){return function(){static $c=0;$c++;return $c; }; };$a=$mk();$b=$mk();$s=0;for($i=0;$i<30;$i++){$s+=$a();if($i%2)$s+=$b(); }var_dump($s,$a(),$b());$c=clone $a;var_dump($c(),$a());
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// byref params
$f=function(&$a,$b){$a+=$b;return $a; };$x=0;for($i=0;$i<40;$i++){$f($x,$i); }var_dump($x);
$arr=[1,2,3];$g=function(array &$q){$q[]=count($q); };for($i=0;$i<10;$i++){$g($arr); }var_dump(count($arr),array_sum($arr));
$o=new stdClass;$o->v=1;for($i=0;$i<10;$i++){$f($o->v,$i); }var_dump($o->v);
try{$h=fn(&$z)=>$z++;for($i=0;$i<5;$i++){$h($i); }}catch(Error $e){echo $e->getMessage(); }var_dump($i);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// byref return
$f=function&($a,$b){return $a+$b; };for($i=0;$i<4;$i++){$r=$f($i,1); }var_dump($r);
$st=function&(){static $v=1;return $v; };for($i=0;$i<4;$i++){$q=&$st();$q++; }var_dump($st());
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
--EXPECTF--
[2,-3,4,1,-1,4,1.5,93]
[15,3,4,2,6,12,2.5,700]
[-97,-97,-98,-102,-96,-98,-99,-93]
[2,-2,97]
[5,4,4,-1,5,"6",2.5,100]
[3,3,5,-2,7,2,1,7]
[2,26,-22,15,87,203,-97,-97,-71,5,29,7,3,3,29]-272
float(5)
float(0)
float(5)
float(1)
int(1250)
float(9.223372036854776E+18)
float(40.5)
int(46)
int(2)
string(5) "abc39"
float(10230)
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  array(1) {
    [0]=>
    int(3)
  }
}
string(3) "str"
int(5)
float(139.5)
int(980)

Warning: Undefined variable $undef in %s on line 24
NULL

Warning: Undefined variable $undef in %s on line 24
NULL

Warning: Undefined variable $undef in %s on line 24
NULL

Warning: Undefined variable $missing in %s on line 25
NULL
NULL
NULL
bool(false)
int(8800)
Too few arguments to function {closure::29}(), 0 passed in  on line 31 and exactly 1 expected40
float(1560)
float(39)
{closure::36}(): Return value must be of type string, null returned30
{closure::34}(): Argument #1 ($a) must be of type int, string given, called in  on line 3730
float(13)
float(13)
int(125)
{closure::43}(): Return value must be of type int, string returned31
string(32) "e536634df67101bab7a8069af189c782"
int(39)
int(-40)
int(2070)
int(5)
int(7960)
int(3540)
int(585)
int(31)
int(16)
int(32)
int(32)
int(780)
int(13)
int(81)
int(46)
int(6)

Notice: Only variable references should be returned by reference in %s on line 68

Notice: Only variable references should be returned by reference in %s on line 68

Notice: Only variable references should be returned by reference in %s on line 68

Notice: Only variable references should be returned by reference in %s on line 68
int(4)
int(5)
