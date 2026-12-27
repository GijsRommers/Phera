--TEST--
A small method converts or refuses its arguments
--FILE--
<?php
class A{public $m=5;function f(int $a){return $a+$this->m;}function g(?string $a){$this->m=5;return $a;}function h(A|int $a){return $this->m;}function i(iterable $a){$this->m=5;}function j(self $a){$this->m=5;return $this;}function k(callable $a){$this->m=5;}function l(bool $a){return $this->m+1;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=$o->f($i%4==0?"$i":$i);$r=[$o->g(null),$o->g($i),$o->h($o),$o->h(1),$o->i([]),$o->j($o)===$o,$o->k("strlen"),$o->l(1)];if($i>2990)$o->f(1.5);if($i>2995)$o->h("x");}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECTF--
array(3) {
  [0]=>
  int(26)
  [1]=>
  array(8) {
    [0]=>
    NULL
    [1]=>
    string(1) "3"
    [2]=>
    int(5)
    [3]=>
    int(5)
    [4]=>
    NULL
    [5]=>
    bool(true)
    [6]=>
    NULL
    [7]=>
    int(6)
  }
  [2]=>
  NULL
}
[Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2]TypeError:A::h(): Argument #1 ($a) must be of type A|int, string given, called in %s on line 4@2
#0 %s(4): A->h('x')
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
[Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2][Implicit conversion from float 1.5 to int loses precision@2]TypeError:A::h(): Argument #1 ($a) must be of type A|int, string given, called in %s on line 4@2
#0 %s(4): A->h('x')
#1 %s(4): t(3000)
#2 %s(3): {closure:%s:4}()
#3 %s(4): show(Object(Closure))
#4 {main}
