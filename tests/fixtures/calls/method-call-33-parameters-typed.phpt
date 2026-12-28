--TEST--
A typed parameter after more than 32 others
--FILE--
<?php
function t($f) { try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('~,? ?(called|passed)? ?in /\S+( on line \d+)?~', '', $e->getMessage()), ' ', count($e->getTrace()), "\n"; } }
class A{function m(int $p0,$p1,int $p2,$p3,int $p4,$p5,int $p6,$p7,int $p8,$p9,int $p10,$p11,int $p12,$p13,int $p14,$p15,int $p16,$p17,int $p18,$p19,int $p20,$p21,int $p22,$p23,int $p24,$p25,int $p26,$p27,int $p28,$p29,int $p30,$p31,int $p32,int $p33){$s=0;if($s===5){$s=7;}$s=$s+3;$t=$s;if($t===4){$t=$s;}$t=$t+$s;if($t<2){$s=1;}return [$p0,$p33];}}
$a=new A;$x="5";$bad="z";for($i=0;$i<3;$i++){t(fn()=>$a->m(0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,$x));t(fn()=>$a->m(0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,$bad));t(fn()=>$a->m($bad,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32));}
--EXPECT--
[0,5]
TypeError: A::m(): Argument #34 ($p33) must be of type int, string given 3
TypeError: A::m(): Argument #1 ($p0) must be of type int, string given 3
[0,5]
TypeError: A::m(): Argument #34 ($p33) must be of type int, string given 3
TypeError: A::m(): Argument #1 ($p0) must be of type int, string given 3
[0,5]
TypeError: A::m(): Argument #34 ($p33) must be of type int, string given 3
TypeError: A::m(): Argument #1 ($p0) must be of type int, string given 3
