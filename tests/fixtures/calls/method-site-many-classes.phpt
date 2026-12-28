--TEST--
A method call that sees objects of several classes in turn
--FILE--
<?php
function t($f) { try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('~,? ?(called|passed)? ?in /\S+( on line \d+)?~', '', $e->getMessage()), ' ', count($e->getTrace()), "\n"; } }
class A{public $v=1;function m($x){$s=0;if($s===5){$s=7;}$s=$s+3;$t=$s;if($t===4){$t=$s;}$t=$t+$s;if($t<2){$s=1;} return "A$x";}function g(){return $this->v;}} class B extends A{public $v="b";function m($x){$s=0;if($s===5){$s=7;}$s=$s+3;$t=$s;if($t===4){$t=$s;}$t=$t+$s;if($t<2){$s=1;} return "B$x";}} class C extends A{function m($x,...$r){return "C$x".count($r);}function g(){return [1];}} class D{public $v;function __call($n,$a){return "$n(".count($a).")";}} class E{function m(&$x){$x.="!";return "E$x";}function g(){throw new Exception("g");}}function run($l){$x="q";$o=[];foreach($l as $p){try{$o[]=$p->m($x);$o[]=$p->g();}catch(Throwable $e){$o[]=$e->getMessage().count($e->getTrace());}}return [$x,$o];}
$l=[new A,new B,new C,new D,new E,new E,new D,new C,new B,new A,new A,new B];for($i=0;$i<3;$i++)t(fn()=>run($l));
--EXPECT--
["q!!",["Aq",1,"Bq","b","Cq0",[1],"m(1)","g(0)","Eq!","g4","Eq!!","g4","m(1)","g(0)","Cq!!0",[1],"Bq!!","b","Aq!!",1,"Aq!!",1,"Bq!!","b"]]
["q!!",["Aq",1,"Bq","b","Cq0",[1],"m(1)","g(0)","Eq!","g4","Eq!!","g4","m(1)","g(0)","Cq!!0",[1],"Bq!!","b","Aq!!",1,"Aq!!",1,"Bq!!","b"]]
["q!!",["Aq",1,"Bq","b","Cq0",[1],"m(1)","g(0)","Eq!","g4","Eq!!","g4","m(1)","g(0)","Cq!!0",[1],"Bq!!","b","Aq!!",1,"Aq!!",1,"Bq!!","b"]]
