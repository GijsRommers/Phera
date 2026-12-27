--TEST--
A small method that ignores an undefined variable
--FILE--
<?php
class C{public $p=1;function dec($a){$this->p--;return $this;}function set($a,$b){$this->p=$b;}function get($a){if($this->p>0){return 1;}return 2;}function plus(int $a,$b){return $this->p+$a;}function typed(?int $a){$this->p++;}}
set_error_handler(function($n,$m,$f,$l){static $c=0;if($c++<12)echo "[$m@$l]\n";return true;});
function t($o,$n){for($i=0;$i<$n;$i++){if($i>$n-3){unset($u);}else{$u=1;} $o->dec($u);$o->set($u,$i);$o->get($u);$o->plus($i,$u);$o->typed($u);}return $o;}
var_dump(t(new C,5),t(new C,4000));
function s($o,$n,$u){for($i=0;$i<$n;$i++){$o->dec($u);}return $o->p;} function r($o,$n){for($i=0;$i<$n;$i++){$o->dec($v);}return $o->p;} var_dump(s(new C,3000,1),r(new C,3000));
--EXPECT--
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
[Undefined variable $u@4]
object(C)#2 (1) {
  ["p"]=>
  int(5)
}
object(C)#3 (1) {
  ["p"]=>
  int(4000)
}
int(-2999)
int(-2999)
