--TEST--
A missing element as an argument
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($a){$s=0;for($i=0;$i<3001;$i++){$s+=add2($a[$i],1);}return $s;}var_dump(t(range(1,3000)));
--EXPECTF--

Warning: Undefined array key 3000 in %s on line 3
int(4504501)
