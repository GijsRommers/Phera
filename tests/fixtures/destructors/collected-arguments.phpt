--TEST--
What a variadic parameter collected is released after the function's variables
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
class D{function __construct(public $n){}function __destruct(){echo "~$this->n ";}
function v(...$a){return $a;}function w(...$a){$b=1;return $b;}function x(...$a){}function u($p,...$a){$q=new D("q");$a=null;echo "in ";return $q;}
function __call($n,$a){return $a;}static function __callStatic($n,$a){return $a;}function __invoke(...$a){return $a;}
function t(...$a){$l=new D("l");throw new Exception("t");}function f(...$a){foreach($a as $x){return $x;}}
function __get($n){$l=new D("l");return new D("r");}}
function g(...$a){$q=new D("q");return $a;}function h(...$a){$q=new D("q");}function nm(...$a){$q=new D("q");return array_keys($a);}
(new D(3))->v(new D(4));echo "| 1\n";
(new D(3))->w(new D(4));echo "| 2\n";
(new D(3))->x(new D(4),new D(5));echo "| 3\n";
(new D(3))->u(new D(4),new D(5));echo "| 4\n";
(new D(3))(new D(4));echo "| 5\n";
(new D(3))->zz(new D(4));echo "| 6\n";
D::zz(new D(4));echo "| 7\n";
$r=(new D(3))->v(new D(4));echo "k ";$r=null;echo "| 8\n";
g(new D(4));echo "| 9\n";
h(new D(4),new D(5));echo "| 10\n";
nm(a:new D(4),b:new D(5));echo "| 11\n";
(new D(3))->f(new D(4),new D(5));echo "| 12\n";
try{(new D(3))->t(new D(4),new D(5));}catch(Exception $e){echo "caught ";}$e=null;echo "| 13\n";
array_map(function(...$a){$q=new D("q");echo "cb ";return 1;},[new D(4),new D(5)]);echo "| 14\n";
array_map(function(...$a){$q=new D("q");echo "cb ";return $a;},[new D(4),new D(5)],[6,7]);echo "| 15\n";
array_filter([1,2],function(...$a){$q=new D("q$a[0]");$a=null;return new D("r");});echo "| 16\n";
call_user_func(function(...$a){$q=new D("q");return $a;},new D(4));echo "| 17\n";
call_user_func_array([new D(3),"v"],[new D(4)]);echo "| 18\n";
try{array_map(function($x){$z=new D($x);if($x==2)throw new Exception;return $z;},[1,2]);}catch(Exception $e){echo "caught ";}$e=null;echo "| 19\n";
try{array_filter([1,2],function(...$x){$z=new D($x[0]);if($x[0]==2)throw new Exception;return $z;});}catch(Exception $e){echo "caught ";}$e=null;echo "| 20\n";
try{array_reduce([1,2],function($c,$x){$z=new D($x);if($x==2)throw new Exception;return $z;},new D("i"));}catch(Exception $e){echo "caught ";}$e=null;echo "| 21\n";
(new D(3))->nope;echo "| 22\n";
isset((new D(3))->nope);echo "| 23\n";
$c=fn(...$a)=>$a;$c(new D(4));echo "| 24\n";
$c=function(...$a){static $s;$s=$a;return $a;};$c(new D(4));echo "k ";$c=null;echo "| 25\n";
function gen(...$a){$q=new D("q");yield 1;yield $a;}foreach(gen(new D(4)) as $x)echo "y ";unset($x);echo "| 26\n";
function ref(&...$a){$q=new D("q");$a[0]=null;}$z=new D(4);ref($z);echo "| 27\n";
new class(new D(4)){function __construct(...$a){$q=new D("q");}};echo "| 28\n";
--EXPECT--
~4 ~3 | 1
~4 ~3 | 2
~4 ~5 ~3 | 3
in ~4 ~q ~5 ~3 | 4
~4 ~3 | 5
~4 ~3 | 6
~4 | 7
~3 k ~4 | 8
~q ~4 | 9
~q ~4 ~5 | 10
~q ~4 ~5 | 11
~4 ~5 ~3 | 12
~l ~3 caught ~4 ~5 | 13
cb ~q cb ~q ~4 ~5 | 14
cb ~q cb ~q ~4 ~5 | 15
~q1 ~r ~q2 ~r | 16
~q ~4 | 17
~4 ~3 | 18
~2 ~1 caught | 19
~1 ~2 caught | 20
~2 caught ~1 ~i | 21
~l ~3 ~r | 22
~3 | 23
~4 | 24
k ~4 | 25
y y ~q ~4 | 26
~4 ~q | 27
~q ~4 | 28
