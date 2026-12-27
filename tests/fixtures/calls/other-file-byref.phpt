--TEST--
A loop calls a function of another file with a reference
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$x=$i;$s+=byref($x);$s+=$x;byref($s,2);}return $s;}var_dump(t(3000),t(3000));
--EXPECT--
int(9015000)
int(9015000)
