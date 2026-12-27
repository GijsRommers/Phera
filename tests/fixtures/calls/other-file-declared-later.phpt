--TEST--
A loop calls a function that it declares itself
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){if($i==2000&&!function_exists("lat")){eval("function lat(\$x){return \$x*3;}");}$s+=$i>2000?lat($i):add2($i);}return $s;}var_dump(t(3000),t(3000));
--EXPECT--
int(9506500)
int(9506500)
