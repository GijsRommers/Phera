--TEST--
A small function gets the wrong type after many rounds
--FILE--
<?php
function f(int $a){return $a+1;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i>2900?"x$i":$i);}return [$s,$r];}try{t(3000);}catch(TypeError $e){echo $e->getLine(),substr($e->getMessage(),0,60),$e->getTrace()[1]["args"][0];}
--EXPECT--
2f(): Argument #1 ($a) must be of type int, string given, cal3000
