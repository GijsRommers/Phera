--TEST--
Getters called on temporaries, with surplus arguments and after their property is unset
--FILE--
<?php
function t($f) { try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('~,? ?(called|passed)? ?in /\S+( on line \d+)?~', '', $e->getMessage()), ' ', count($e->getTrace()), "\n"; } }
class A{public $a=1;public ?int $n=null;public int $u;private array $l=[1];public string $s="x";function a(){return $this->a;}function n(){return $this->n;}function u(){return $this->u;}function l(){return $this->l;}function s():string{return $this->s;}function i():int{return $this->a;}}
class D extends A{function __destruct(){echo "d";}}for($i=0;$i<3;$i++){t(fn()=>(new D)->a());t(fn()=>(new D)->l());t(fn()=>(new D)->s());echo (new D)->a(),"|";if((new D)->a())echo "y";}
--EXPECT--
d1
d[1]
d"x"
d1|dyd1
d[1]
d"x"
d1|dyd1
d[1]
d"x"
d1|dy
