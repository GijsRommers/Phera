--TEST--
The backtrace of a division by zero in a small function
--FILE--
<?php
function f($a,$b){return $a%$b;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f($i,2995-$i);}return [$s,$r];}try{t(3000);}catch(DivisionByZeroError $e){echo $e->getMessage(),$e->getLine(),json_encode($e->getTrace()[0]["args"]);}
--EXPECT--
Modulo by zero2[2995,0]
