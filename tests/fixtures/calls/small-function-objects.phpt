--TEST--
Objects passed to small functions are destroyed in time
--FILE--
<?php
$log=[];class D{public $n;function __construct($n){$this->n=$n;}function __destruct(){global $log;$log[]=$this->n;}}function f($a){return 1;}function g($a){return $a;}function h($a){return $a===null?0:1;}
function t($n){$s=0;$r=null;for($i=0;$i<$n;$i++){$s+=f(new D($i));$r=g(new D(-$i));$s+=h(new D(7));$o=new D(8);$s+=h($o);$s+=count($GLOBALS["log"]);}return [$s,$r];}var_dump(t(50),count($log),array_slice($log,0,12));
--EXPECT--
array(2) {
  [0]=>
  int(5150)
  [1]=>
  object(D)#3 (1) {
    ["n"]=>
    int(-49)
  }
}
int(199)
array(12) {
  [0]=>
  int(0)
  [1]=>
  int(7)
  [2]=>
  int(1)
  [3]=>
  int(0)
  [4]=>
  int(7)
  [5]=>
  int(8)
  [6]=>
  int(2)
  [7]=>
  int(-1)
  [8]=>
  int(7)
  [9]=>
  int(8)
  [10]=>
  int(3)
  [11]=>
  int(-2)
}
