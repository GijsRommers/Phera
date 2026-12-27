--TEST--
Arguments that change the variables of other arguments
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;){$s+=add2($i++,$i);$s+=three($i,$i=$i+1,$i);}return $s;}var_dump(t(3000));
--EXPECT--
int(254434500)
