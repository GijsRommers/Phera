--TEST--
The backtrace of an exception from a function of another file
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=boom($i,y:$i+1);}return $s;}for($q=0;$q<3;$q++)try{t(3000);}catch(Exception $e){echo $e->getMessage(),$e->getLine(),json_encode(array_map(fn($f)=>[$f["line"],$f["function"],$f["args"]??0],$e->getTrace())),"\n";}
--EXPECT--
boom 2900 29019[[3,"boom",[2900,2901]],[3,"t",[3000]]]
boom 2900 29019[[3,"boom",[2900,2901]],[3,"t",[3000]]]
boom 2900 29019[[3,"boom",[2900,2901]],[3,"t",[3000]]]
