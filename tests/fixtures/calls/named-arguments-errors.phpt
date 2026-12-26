--TEST--
Mistakes in named arguments, on every round of a loop
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
function all($f,$n=200){$first=null;$same=0;for($i=0;$i<$n;$i++){ob_start();try{$f(7);}catch(Throwable $e){echo get_class($e),': ',$e->getMessage(),' @',$e->getLine(),"\n",$e->getTraceAsString(),"\n";}$t=ob_get_clean();$first??=$t;$same+=$t===$first;}echo $first,"-- $same\n";}
class D{
function __construct(public $n){}function __destruct(){echo "~$this->n ";}}
function f($a,$b=2,$c=3){return 1;}
all(fn()=>f(b:1));
all(fn()=>f(1,a:2));
all(fn()=>f(1,d:2));
all(fn()=>f(a:1,b:2,c:3,d:4));
all(fn()=>f());
all(fn()=>f(c:3));
--EXPECT--
ArgumentCountError: f(): Argument #1 ($a) not passed @6
#0 FILE(7): f(NULL, 1)
#1 FILE(3): {closure:FILE:7}(7)
#2 FILE(7): all(Object(Closure))
#3 {main}
-- 200
Error: Named parameter $a overwrites previous argument @8
#0 FILE(3): {closure:FILE:8}(7)
#1 FILE(8): all(Object(Closure))
#2 {main}
-- 200
Error: Unknown named parameter $d @9
#0 FILE(3): {closure:FILE:9}(7)
#1 FILE(9): all(Object(Closure))
#2 {main}
-- 200
Error: Unknown named parameter $d @10
#0 FILE(3): {closure:FILE:10}(7)
#1 FILE(10): all(Object(Closure))
#2 {main}
-- 200
ArgumentCountError: Too few arguments to function f(), 0 passed in FILE on line 11 and at least 1 expected @6
#0 FILE(11): f()
#1 FILE(3): {closure:FILE:11}(7)
#2 FILE(11): all(Object(Closure))
#3 {main}
-- 200
ArgumentCountError: f(): Argument #1 ($a) not passed @6
#0 FILE(12): f(NULL, NULL, 3)
#1 FILE(3): {closure:FILE:12}(7)
#2 FILE(12): all(Object(Closure))
#3 {main}
-- 200
