--TEST--
An argument passed twice after many rounds
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=$i<2900?add2($i):add2($i,a:2);}return $s;}try{t(3000);}catch(Error $e){echo $e->getMessage(),$e->getLine(),"\n";}
--EXPECT--
Named parameter $a overwrites previous argument3
