--TEST--
Small methods that compare
--FILE--
<?php
class A{public $a=7;public $n=null;public $s="x";public ?A $o=null;public $l=[];function f(){return $this->n===null;}function g(){return $this->s!==null;}function h($x){return $this->a<$x;}function i($x){return $this->a==$x;}function j():bool{return $this->o===null;}function k(){return $this->l===[];}function l($x){return $this->s===$x;}}
set_error_handler(function($n,$m,$f,$l){echo "[$m@$l]";return true;});function show($f){try{var_dump($f());}catch(Throwable $e){echo get_class($e),":",$e->getMessage(),"@",$e->getLine(),"\n",preg_replace("~/\\S*/~","",$e->getTraceAsString()),"\n";}}
function t($n){$o=new A;$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=(int)$o->f()+(int)$o->g()+(int)$o->h($i)+(int)$o->i($i)+(int)$o->j()+(int)$o->k()+(int)$o->l("x");if($i==2000){$o->n=1;$o->o=$o;$o->l[]=1;$o->s=null;}$r=[$o->i("7"),$o->i(7.0),$o->h(INF),$o->h("a"),$o->l(null)];}return [$s,$r,null];}show(fn()=>t(4));show(fn()=>t(3000));show(fn()=>t(3000));
--EXPECT--
array(3) {
  [0]=>
  int(20)
  [1]=>
  array(5) {
    [0]=>
    bool(true)
    [1]=>
    bool(true)
    [2]=>
    bool(true)
    [3]=>
    bool(true)
    [4]=>
    bool(false)
  }
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(12998)
  [1]=>
  array(5) {
    [0]=>
    bool(true)
    [1]=>
    bool(true)
    [2]=>
    bool(true)
    [3]=>
    bool(true)
    [4]=>
    bool(true)
  }
  [2]=>
  NULL
}
array(3) {
  [0]=>
  int(12998)
  [1]=>
  array(5) {
    [0]=>
    bool(true)
    [1]=>
    bool(true)
    [2]=>
    bool(true)
    [3]=>
    bool(true)
    [4]=>
    bool(true)
  }
  [2]=>
  NULL
}
