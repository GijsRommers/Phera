--TEST--
A key that offsetGet changes by reference is read again at the next step (match)
--FILE--
<?php
class T implements ArrayAccess{public $log=[];function offsetGet($k):mixed{global $hook;$this->log[]="g".json_encode($k);if($hook)$hook();return $this;}function offsetSet($k,$v):void{global $hook;$this->log[]="s".json_encode($k).json_encode($v instanceof T?"T":$v);if($hook)$hook();}function offsetExists($k):bool{global $hook;$this->log[]="e".json_encode($k);if($hook)$hook();return true;}function offsetUnset($k):void{global $hook;$this->log[]="u".json_encode($k);if($hook)$hook();}function __get($n){global $hook;$this->log[]="p$n";if($hook)$hook();return $this;}function done(){echo implode(" ",$this->log),"\n";$this->log=[];}}
$hook=null;$t=new T;
class R{public $kept;function ref(&$x){global $hook;$hook=function()use(&$x){$x.="!";};return 1;}function val($x){return $x;}}
$r=new R;
set_error_handler(function($n,$m){global $hook;echo "[$m]";if($hook)$hook();return true;});
class D{function __construct(public $n){}function __destruct(){global $hook;echo "~";if($hook)$hook();}}
function f($t,$r,$n){$v=match(true){isset($t[$n][$n])=>$r->ref($n),default=>0};$a=$t[$n][$n];return $n.$v;}
function &g($t,$r,&$n){$v=match(true){isset($t[$n][$n])=>$r->ref($n),default=>0};$a=$t[$n][$n];$zz= $n.$v;return $zz;}
class C{private $n="p";function f($t,$r,$n){$v=match(true){isset($t[$n][$n])=>$r->ref($n),default=>0};$a=$t[$n][$n];return $n.$v;}}
for($z=0;$z<3;$z++){foreach(["a","bb"] as $k){$hook=null;echo f($t,$r,$k),"|";$t->done();$hook=null;echo (new C)->f($t,$r,$k),"|";$t->done();$hook=null;$kk=$k;echo json_encode(g($t,$r,$kk)),$kk,"|";$t->done();}}
--EXPECT--
a!!1|e"a" g"a" e"a" g"a" g"a!"
a!!1|e"a" g"a" e"a" g"a" g"a!"
"a!!1"a!!|e"a" g"a" e"a" g"a" g"a!"
bb!!1|e"bb" g"bb" e"bb" g"bb" g"bb!"
bb!!1|e"bb" g"bb" e"bb" g"bb" g"bb!"
"bb!!1"bb!!|e"bb" g"bb" e"bb" g"bb" g"bb!"
a!!1|e"a" g"a" e"a" g"a" g"a!"
a!!1|e"a" g"a" e"a" g"a" g"a!"
"a!!1"a!!|e"a" g"a" e"a" g"a" g"a!"
bb!!1|e"bb" g"bb" e"bb" g"bb" g"bb!"
bb!!1|e"bb" g"bb" e"bb" g"bb" g"bb!"
"bb!!1"bb!!|e"bb" g"bb" e"bb" g"bb" g"bb!"
a!!1|e"a" g"a" e"a" g"a" g"a!"
a!!1|e"a" g"a" e"a" g"a" g"a!"
"a!!1"a!!|e"a" g"a" e"a" g"a" g"a!"
bb!!1|e"bb" g"bb" e"bb" g"bb" g"bb!"
bb!!1|e"bb" g"bb" e"bb" g"bb" g"bb!"
"bb!!1"bb!!|e"bb" g"bb" e"bb" g"bb" g"bb!"
