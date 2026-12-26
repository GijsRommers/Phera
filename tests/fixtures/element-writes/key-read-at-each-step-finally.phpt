--TEST--
A key that offsetGet changes by reference is read again at the next step (finally)
--FILE--
<?php
class T implements ArrayAccess{public $log=[];function offsetGet($k):mixed{global $hook;$this->log[]="g".json_encode($k);if($hook)$hook();return $this;}function offsetSet($k,$v):void{global $hook;$this->log[]="s".json_encode($k).json_encode($v instanceof T?"T":$v);if($hook)$hook();}function offsetExists($k):bool{global $hook;$this->log[]="e".json_encode($k);if($hook)$hook();return true;}function offsetUnset($k):void{global $hook;$this->log[]="u".json_encode($k);if($hook)$hook();}function __get($n){global $hook;$this->log[]="p$n";if($hook)$hook();return $this;}function done(){echo implode(" ",$this->log),"\n";$this->log=[];}}
$hook=null;$t=new T;
class R{public $kept;function ref(&$x){global $hook;$hook=function()use(&$x){$x.="!";};return 1;}function val($x){return $x;}}
$r=new R;
set_error_handler(function($n,$m){global $hook;echo "[$m]";if($hook)$hook();return true;});
class D{function __construct(public $n){}function __destruct(){global $hook;echo "~";if($hook)$hook();}}
function f($t,$r,$n){for($i=0;$i<2;$i++){try{$a=$t[$n][$n];continue;}finally{$r->ref($n);}}$a=$t[$n][$n];return $n;}
function &g($t,$r,&$n){for($i=0;$i<2;$i++){try{$a=$t[$n][$n];continue;}finally{$r->ref($n);}}$a=$t[$n][$n];$zz= $n;return $zz;}
class C{private $n="p";function f($t,$r,$n){for($i=0;$i<2;$i++){try{$a=$t[$n][$n];continue;}finally{$r->ref($n);}}$a=$t[$n][$n];return $n;}}
for($z=0;$z<3;$z++){foreach(["a","bb"] as $k){$hook=null;echo f($t,$r,$k),"|";$t->done();$hook=null;echo (new C)->f($t,$r,$k),"|";$t->done();$hook=null;$kk=$k;echo json_encode(g($t,$r,$kk)),$kk,"|";$t->done();}}
--EXPECT--
a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
"a!!!!"a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
"bb!!!!"bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
"a!!!!"a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
"bb!!!!"bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
"a!!!!"a!!!!|g"a" g"a" g"a" g"a!" g"a!!" g"a!!!"
bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
"bb!!!!"bb!!!!|g"bb" g"bb" g"bb" g"bb!" g"bb!!" g"bb!!!"
