--TEST--
A callback of a sort that frees objects
--FILE--
<?php
class D{function __construct(public $v){}function __destruct(){echo "~",$this->v;}} function t(){$a=[];for($i=0;$i<9;$i++)$a[]=new D(($i*4)%9);usort($a,function($x,$y){$t=new D("t");return $x->v<=>$y->v;});echo "
";unset($a);echo "
";} t();
--EXPECT--
~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t~t
~0~1~2~3~4~5~6~7~8
