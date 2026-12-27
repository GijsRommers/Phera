--TEST--
A strict file calls a function of another file
--FILE--
<?php declare(strict_types=1);
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=typed("$i",b:"2.5");}return $s;}try{var_dump(t(3000));}catch(TypeError $e){echo $e->getMessage(),$e->getLine();}
--EXPECTF--
typed(): Argument #1 ($a) must be of type int, string given, called in %s on line 38
