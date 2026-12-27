--TEST--
More arguments than parameters for a function of another file
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=add2($i,1,99);$s+=fga($i,1,2,3,4);}return $s;}var_dump(t(3000),t(3000));
--EXPECT--
int(27012000)
int(27012000)
