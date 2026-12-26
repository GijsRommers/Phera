--TEST--
A fiber that stops in the middle of a sort
--FILE--
<?php
$f=new Fiber(function(){$a=range(1,12);$c=0;usort($a,function($x,$y)use(&$c){if(++$c%5==0)Fiber::suspend($c);return $y<=>$x;});return $a;}); $r=$f->start(); while(!$f->isTerminated()){echo $r," ";$r=$f->resume();} echo json_encode($f->getReturn());
--EXPECT--
5 10 15 20 25 30 35 40 45 [12,11,10,9,8,7,6,5,4,3,2,1]
