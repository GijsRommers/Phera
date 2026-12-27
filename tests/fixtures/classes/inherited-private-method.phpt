--TEST--
An inherited private method hides nothing
--FILE--
<?php
class N{private function p($x=0){return "N::p$x";}private static function s($x=0){return "N::s$x";}function __n($o){return $o->p(1);}}
class N1 extends N{function dyn($o,$m){return $o->$m(1);}function dir($o){return $o->p(2);}function cuf($o){return call_user_func([$o,'p'],3);}function arr($o){return [$o,'p'](4);}function fc($o){return $o->p(...)(5);}function map($o){return array_map([$o,'p'],[6,7]);}
 static function st($o){return $o->p(8);}function stat($o){return $o::s(9);}function named($o){return $o->p(x:10);}function spread($o){return $o->p(...[11]);}function callable_($o){return is_callable([$o,'p']);}function this_(){return $this->p(12);}function cufs($o){return call_user_func([$o::class,'s'],13);}function cl(){return Closure::fromCallable([$this,'p'])(14);}}
class N2 extends N1{public function p($x=0){return "N2::p$x";}public static function s($x=0){return "N2::s$x";}}
class N3 extends N2{}
class M1 extends N{function __call($n,$a){return "call $n";}static function __callStatic($n,$a){return "cs $n";}function dir($o){return $o->p(2);}function stat($o){return $o::s(9);}}
class M2 extends M1{public function p($x=0){return "M2::p$x";}public static function s($x=0){return "M2::s$x";}}
class P2 extends N1{protected function p($x=0){return "P2::p$x";}}
function t($f){try{$r=$f();echo is_array($r)?implode(",",$r):var_export($r,true),"\n";}catch(Error $e){echo $e->getMessage(),"\n";}}
foreach([new N2,new N3,new N1,new P2,new N] as $o)foreach(['dir','cuf','arr','fc','map','stat','named','spread','callable_','cufs'] as $m){if(get_class($o)=='N1'&&($m=='cuf'||$m=='map'))continue;echo get_class($o)," $m: ";t(fn()=>(new N1)->$m($o));t(fn()=>(new N1)->$m($o));if($o instanceof N1){echo "self ";t(fn()=>$o->$m($o));}}
foreach([new N2,new N3,new N1,new P2] as $o){t(fn()=>(new N1)->dyn($o,'p'));t(fn()=>N1::st($o));t(fn()=>$o->this_());if(get_class($o)!='N1')t(fn()=>$o->cl());t(fn()=>$o->__n($o));t(fn()=>$o->p(1));}
foreach([new M2,new M1] as $o){t(fn()=>(new M1)->dir($o));t(fn()=>(new M1)->stat($o));t(fn()=>$o->dir($o));}
function hot($a,$b,$n){$r='';for($i=0;$i<$n;$i++){$r=$a->dir($b);}return $r;} t(fn()=>hot(new N1,new N2,3000));t(fn()=>hot(new N1,new N2,3000));t(fn()=>hot(new N1,new P2,3000));
--EXPECT--
N2 dir: 'N2::p2'
'N2::p2'
self 'N2::p2'
N2 cuf: 'N2::p3'
'N2::p3'
self 'N2::p3'
N2 arr: 'N2::p4'
'N2::p4'
self 'N2::p4'
N2 fc: 'N2::p5'
'N2::p5'
self 'N2::p5'
N2 map: N2::p6,N2::p7
N2::p6,N2::p7
self N2::p6,N2::p7
N2 stat: 'N2::s9'
'N2::s9'
self 'N2::s9'
N2 named: 'N2::p10'
'N2::p10'
self 'N2::p10'
N2 spread: 'N2::p11'
'N2::p11'
self 'N2::p11'
N2 callable_: true
true
self true
N2 cufs: 'N2::s13'
'N2::s13'
self 'N2::s13'
N3 dir: 'N2::p2'
'N2::p2'
self 'N2::p2'
N3 cuf: 'N2::p3'
'N2::p3'
self 'N2::p3'
N3 arr: 'N2::p4'
'N2::p4'
self 'N2::p4'
N3 fc: 'N2::p5'
'N2::p5'
self 'N2::p5'
N3 map: N2::p6,N2::p7
N2::p6,N2::p7
self N2::p6,N2::p7
N3 stat: 'N2::s9'
'N2::s9'
self 'N2::s9'
N3 named: 'N2::p10'
'N2::p10'
self 'N2::p10'
N3 spread: 'N2::p11'
'N2::p11'
self 'N2::p11'
N3 callable_: true
true
self true
N3 cufs: 'N2::s13'
'N2::s13'
self 'N2::s13'
N1 dir: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
self Call to private method N::p() from scope N1
N1 arr: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
self Call to private method N::p() from scope N1
N1 fc: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
self Call to private method N::p() from scope N1
N1 stat: Call to private method N::s() from scope N1
Call to private method N::s() from scope N1
self Call to private method N::s() from scope N1
N1 named: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
self Call to private method N::p() from scope N1
N1 spread: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
self Call to private method N::p() from scope N1
N1 callable_: false
false
self false
N1 cufs: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method N1::s()
call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method N1::s()
self call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method N1::s()
P2 dir: 'P2::p2'
'P2::p2'
self 'P2::p2'
P2 cuf: 'P2::p3'
'P2::p3'
self 'P2::p3'
P2 arr: 'P2::p4'
'P2::p4'
self 'P2::p4'
P2 fc: 'P2::p5'
'P2::p5'
self 'P2::p5'
P2 map: P2::p6,P2::p7
P2::p6,P2::p7
self P2::p6,P2::p7
P2 stat: Call to private method N::s() from scope N1
Call to private method N::s() from scope N1
self Call to private method N::s() from scope N1
P2 named: 'P2::p10'
'P2::p10'
self 'P2::p10'
P2 spread: 'P2::p11'
'P2::p11'
self 'P2::p11'
P2 callable_: true
true
self true
P2 cufs: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method P2::s()
call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method P2::s()
self call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method P2::s()
N dir: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
N cuf: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method N::p()
call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method N::p()
N arr: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
N fc: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
N map: array_map(): Argument #1 ($callback) must be a valid callback or null, cannot access private method N::p()
array_map(): Argument #1 ($callback) must be a valid callback or null, cannot access private method N::p()
N stat: Call to private method N::s() from scope N1
Call to private method N::s() from scope N1
N named: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
N spread: Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
N callable_: false
false
N cufs: call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method N::s()
call_user_func(): Argument #1 ($callback) must be a valid callback, cannot access private method N::s()
'N2::p1'
'N2::p8'
'N2::p12'
'N2::p14'
'N::p1'
'N2::p1'
'N2::p1'
'N2::p8'
'N2::p12'
'N2::p14'
'N::p1'
'N2::p1'
Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
Call to private method N::p() from scope N1
'N::p1'
Call to private method N::p() from global scope
'P2::p1'
'P2::p8'
'P2::p12'
'P2::p14'
'N::p1'
Call to protected method P2::p() from global scope
'M2::p2'
'M2::s9'
'M2::p2'
'call p'
'call s'
'call p'
'N2::p2'
'N2::p2'
'P2::p2'
