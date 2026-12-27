--TEST--
An argument of the wrong type after many rounds
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=typed($i>2800?"x":$i);}return $s;}try{t(3000);}catch(TypeError $e){echo preg_replace("~/\\S*/~","",$e->getMessage()),$e->getLine(),"\n";}
--EXPECTF--
typed(): Argument #1 ($a) must be of type int, string given, called in %s on line 38
