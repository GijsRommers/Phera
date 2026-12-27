--TEST--
A loop in a namespace calls its own function and the global one
--FILE--
<?php namespace App;
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
require __DIR__."/names-of-other-files/namespaced.inc";function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=own($i)+add2($i)+\add2($i);}return $s;}var_dump(t(3000));
--EXPECT--
int(16507500)
