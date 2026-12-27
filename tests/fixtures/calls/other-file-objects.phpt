--TEST--
Objects passed by name are destroyed in time
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
function t($n){$s=0;for($i=1;$i<=$n;$i++){$o=keep(new D($i));if($i%1000==0)$s+=$o->n;$o=null;}return $s;}var_dump(t(3000),count($log),array_slice($log,0,4));
--EXPECT--
int(6000)
int(3000)
array(4) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
}
