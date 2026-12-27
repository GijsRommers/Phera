--TEST--
Properties as arguments
--FILE--
<?php
require __DIR__."/names-of-other-files/functions.inc";$log=[];$g=0;$fin=0;
class P2{public $x=1;public ?int $y;private $z=3;public array $l=[1,2];function t($n){$s=0;for($i=0;$i<$n;$i++){$s+=add2($this->x,$this->z)+add2($this->l[$i%2]);$this->x=$i;}return $s;}}function u($o,$n){$s=0;for($i=0;$i<$n;$i++){$s+=add2($o->x,b:$o->x);$o->x=$i%9;}return $s;}$o=new P2;var_dump($o->t(3000),u($o,3000));
--EXPECT--
int(4515002)
int(29976)
