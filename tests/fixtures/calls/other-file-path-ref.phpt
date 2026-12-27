--TEST--
Elements that are references as arguments
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($a){$s=0;$r=&$a[5];for($i=0;$i<3000;$i++){$r=$i;$s+=add2($a[$i],1);$s+=byref($a[7]);}return $s;}var_dump(t(range(1,3000)));
--EXPECT--
int(9030006)
