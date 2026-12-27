--TEST--
A method call in a closure that is bound to one class after another
--FILE--
<?php
function t($f) { try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('~,? ?(called|passed)? ?in /\S+( on line \d+)?~', '', $e->getMessage()), ' ', count($e->getTrace()), "\n"; } }
class A{private function p(){$s=0;if($s===5){$s=7;}$s=$s+3;$t=$s;if($t===4){$t=$s;}$t=$t+$s;if($t<2){$s=1;}return "Ap";}protected function q(){return "Aq";}public function u(){return "Au";}private $v="Av";private function w(){return $this->v;}static function own(){return function($o){return [$o->p(),$o->w()];};}function all($o){return [$o->p(),$o->q(),$o->u(),$o->w()];}}
class B extends A{public function p(){$s=0;if($s===5){$s=7;}$s=$s+3;$t=$s;if($t===4){$t=$s;}$t=$t+$s;if($t<2){$s=1;}return "Bp";}protected function q(){return "Bq";}public function w(){return "Bw";}function mine($o){return [$o->p(),$o->q(),$o->u(),$o->w()];}}
class Z{function p(){return "Zp";}function w(){return "Zw";}}
$f=function($o){return [$o->p(),$o->w()];};$l=[new A,new B,new Z];foreach([A::class,B::class,Z::class,A::class,null] as $s)foreach($l as $o){$h=$s?Closure::bind($f,null,$s):$f;t(fn()=>$h($o));}$g=A::own();foreach($l as $o)t(fn()=>$g($o));
--EXPECT--
["Ap","Av"]
["Ap","Av"]
["Zp","Zw"]
Error: Call to private method A::p() from scope B 3
["Bp","Bw"]
["Zp","Zw"]
Error: Call to private method A::p() from scope Z 3
["Bp","Bw"]
["Zp","Zw"]
["Ap","Av"]
["Ap","Av"]
["Zp","Zw"]
Error: Call to private method A::p() from global scope 3
["Bp","Bw"]
["Zp","Zw"]
["Ap","Av"]
["Ap","Av"]
["Zp","Zw"]
