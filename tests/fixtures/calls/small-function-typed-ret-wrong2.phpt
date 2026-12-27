--TEST--
A small function returns the wrong type after many rounds
--FILE--
<?php
function f($a):int{if($a>2990)return null;return $a;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i);}return [$s,$r];}try{t(3000);}catch(TypeError $e){echo $e->getMessage(),$e->getLine();}
--EXPECT--
f(): Return value must be of type int, null returned2
