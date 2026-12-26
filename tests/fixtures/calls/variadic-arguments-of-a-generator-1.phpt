--TEST--
A generator keeps its variadic and surplus arguments
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){echo "~",$this->n," ";}}
function g(...$a){yield func_num_args();$a=[];yield func_get_args();$l=new D("l");yield 1;}
foreach(g(1,2,3) as $v)var_dump($v);
$g=g(new D("a"),new D("b"));
$g->current();
$g->next();
$g=null;
echo "\n";
function h($x){yield func_get_args();yield func_num_args();}
foreach(h(1,2,3) as $v)var_dump($v);
$g=h(new D("m"),new D("n"));
$g->current();
unset($g);
echo "\n";
--EXPECT--
int(3)
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
int(1)
~l ~a ~b 
array(3) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
}
int(3)
~m ~n
