--TEST--
Named arguments in another order than the parameters
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$s+=three(c:$i+1,b:$s%7,a:$i%5);}return $s;}var_dump(t(3000),t(3000));
--EXPECT--
int(5194470)
int(5194470)
