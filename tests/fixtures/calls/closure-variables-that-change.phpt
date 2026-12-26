--TEST--
The variable that holds a closure changes while the closure runs
--FILE--
<?php
// reassign running
$log=[];$f=function($n)use(&$f,&$log){if($n==3){$f=function($m)use(&$log){$log[]="new$m";return $m*100; }; }$x=$n+1;$log[]="old$n";return $x; };
$s=0;for($i=0;$i<8;$i++){$s+=$f($i); }var_dump($s,$log);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// reassign nodtor
function mk_reassignnodtor(&$f,$k){$a=[$k,$k+1];$f=function($n)use(&$f,$a,$k){if($n%4==3){$f=null;mk_reassignnodtor($f,$k+1); }$x=$n+$a[0]+$a[1];return $x; }; }
mk_reassignnodtor($f,1);$s=0;for($i=0;$i<40;$i++){$s+=$f($i); }var_dump($s);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// callee changes
$f=function($a=0,$b=0){$x=1+(int)$b;return $x; };$g=$f;for($i=0;$i<5;$i++){$f=$g;$r=$f($f=null,$i);var_dump($r,$f); }
$f=$g;for($i=0;$i<5;$i++){$f=$g;$r=$f($i,$f=5);var_dump($r); }
$h=function(&$x,$y=1){$x=null;return $y; };for($i=0;$i<3;$i++){$k=$h;$r=$k($k,2);var_dump($r,$k); }
set_error_handler(function($n,$m)use(&$z){echo $m,"\n";$z=fn()=>1;return true; });for($i=0;$i<2;$i++){unset($z);try{var_dump($z()); }catch(Error $e){echo $e->getMessage(),"\n"; }}
restore_error_handler();
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// callee globals
$gf=function($x){global $gf;if($x==3)$gf=fn($y)=>$y*100;$q=$x+1;return $q; };for($i=0;$i<7;$i++){$r=$gf($i);echo $r,' '; }echo "\n";
$gh=function($x){$GLOBALS['gh']=fn($y)=>$y*7;return $x; };for($i=1;$i<6;$i++){echo $gh($i),' '; }echo "\n";
function inc2(){for($i=0;$i<3;$i++){$l=fn($x)=>$x;$n='l';echo $$n($i),${'l'}($i),' '; }}inc2();extract(['ex'=>fn($x)=>-$x]);for($i=0;$i<3;$i++)echo $ex($i),"\n";
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// unset callee
function go_unsetcallee($n){$f=function($x)use(&$f){if($x==2)unset($f);return $x; };$k=$f;$s=0;for($i=0;$i<$n;$i++){$s+=$k($i); }return $s; }var_dump(go_unsetcallee(30));
$GLOBALS['gf']=function($x){unset($GLOBALS['gf']);return $x+1; };for($i=0;$i<2;$i++){try{var_dump($gf($i)); }catch(Error $e){echo $e->getMessage(),"\n"; }}
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// ref captures
$n=0;$f=function($x)use(&$n){$n+=$x;return $n; };for($i=0;$i<60;$i++){$r=$f($i); }var_dump($n,$r);
$arr=[];$g=function($x)use(&$arr){$arr[]=$x; };for($i=0;$i<60;$i++){$g($i); }var_dump(count($arr),array_sum($arr));
$c=0;$h=function()use(&$c){return ++$c; };$s=0;for($i=0;$i<60;$i++){$s+=$h();if($i%10==0)$c=0; }var_dump($s,$c);
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
// callee in generator
$mk=function($f){$i=0;while(true){$r=$f(yield $i,yield $i+1);$f=fn($a,$b)=>$a-$b;$i=$r; }};$g=$mk(fn($a,$b)=>$a+$b);$g->current();for($i=0;$i<12;$i++){$r=$g->send($i);echo $r,' '; }echo "\n";
$t=function($f){try{return $f(1); }finally{$f=null;echo 'fin '; }};for($i=0;$i<4;$i++){echo $t(fn($x)=>$x+$i),"\n"; }
unset($f, $g, $h, $k, $a, $b, $c, $d, $r, $q, $s, $o, $t, $n, $fs, $z);
--EXPECTF--
int(2210)
array(8) {
  [0]=>
  string(4) "old0"
  [1]=>
  string(4) "old1"
  [2]=>
  string(4) "old2"
  [3]=>
  string(4) "old3"
  [4]=>
  string(4) "new4"
  [5]=>
  string(4) "new5"
  [6]=>
  string(4) "new6"
  [7]=>
  string(4) "new7"
}
int(1260)
int(1)
NULL
int(2)
NULL
int(3)
NULL
int(4)
NULL
int(5)
NULL
int(6)
int(6)
int(6)
int(6)
int(6)
int(2)
NULL
int(2)
NULL
int(2)
NULL
Undefined variable $z
Value of type null is not callable
Undefined variable $z
Value of type null is not callable
1 2 3 4 400 500 600 
1 14 21 28 35 
00 11 22 0
-1
-2
int(435)
int(1)

Warning: Undefined variable $gf in %s on line 24
Value of type null is not callable
int(1770)
int(1770)
int(60)
int(1770)
int(321)
int(9)
1 1 2 -1 0 -1 0 -1 0 -1 0 -1 
fin 1
fin 2
fin 3
fin 4
