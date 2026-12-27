--TEST--
A property that becomes magic as an argument
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
class G{function __get($n){echo $n;return 5;}}function u($o,$n){$s=0;for($i=0;$i<$n;$i++){$s+=add2($o->x,3);if($i==2995)$o=new G;}return $s;}var_dump(u(new class{public $x=4;},3000));
--EXPECT--
xxxxint(21004)
