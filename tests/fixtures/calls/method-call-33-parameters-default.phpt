--TEST--
Default values of more than 32 parameters
--FILE--
<?php
function t($f) { try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('~,? ?(called|passed)? ?in /\S+( on line \d+)?~', '', $e->getMessage()), ' ', count($e->getTrace()), "\n"; } }
class A{function m($p0,$q0=0,$q1=1,$q2=2,$q3=3,$q4=4,$q5=5,$q6=6,$q7=7,$q8=8,$q9=9,$q10=10,$q11=11,$q12=12,$q13=13,$q14=14,$q15=15,$q16=16,$q17=17,$q18=18,$q19=19,$q20=20,$q21=21,$q22=22,$q23=23,$q24=24,$q25=25,$q26=26,$q27=27,$q28=28,$q29=29,$q30=30,$q31=31){$s=0;if($s===5){$s=7;}$s=$s+3;$t=$s;if($t===4){$t=$s;}$t=$t+$s;if($t<2){$s=1;}return [$p0,$q31,func_get_args()];}}
$a=new A;for($i=0;$i<3;$i++){t(fn()=>$a->m(9));t(fn()=>$a->m(9,8));}t(fn()=>$a->m(1,q31:"named"));
--EXPECT--
[9,31,[9]]
[9,31,[9,8]]
[9,31,[9]]
[9,31,[9,8]]
[9,31,[9]]
[9,31,[9,8]]
[1,"named",[1,0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,"named"]]
