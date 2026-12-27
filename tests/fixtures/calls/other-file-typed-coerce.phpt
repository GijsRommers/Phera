--TEST--
Arguments that a loop passes to another file are converted
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=typed("$i",b:"2.5");}return $s;}var_dump(t(3000),t(3000));
--EXPECT--
float(4521000)
float(4521000)
