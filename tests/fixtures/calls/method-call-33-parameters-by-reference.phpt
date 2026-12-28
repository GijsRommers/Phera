--TEST--
A by-reference parameter after more than 32 others
--FILE--
<?php
function t($f) { try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('~,? ?(called|passed)? ?in /\S+( on line \d+)?~', '', $e->getMessage()), ' ', count($e->getTrace()), "\n"; } }
class A{function m($p0,$p1,$p2,$p3,$p4,$p5,$p6,$p7,$p8,$p9,$p10,$p11,$p12,$p13,$p14,$p15,$p16,$p17,$p18,$p19,$p20,$p21,$p22,$p23,$p24,$p25,$p26,$p27,$p28,$p29,$p30,$p31,$p32,&$r){$s=0;if($s===5){$s=7;}$s=$s+3;$t=$s;if($t===4){$t=$s;}$t=$t+$s;if($t<2){$s=1;}$r++;return $r;}}
function g(){$a=new A;$x=1;$u="s";for($i=0;$i<4;$i++){$a->m(0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,$x);}t(function()use($a){return $a->m(0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,5);});return $x;}t('g');
--EXPECT--
Error: A::m(): Argument #34 ($r) could not be passed by reference 4
5
