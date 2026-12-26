--TEST--
A sort whose callback takes a class
--FILE--
<?php
class A{function __construct(public $v){}} class B extends A{} $a=[];for($i=0;$i<20;$i++)$a[]=$i%3?new A(($i*7)%20):new B(($i*7)%20); usort($a,fn(A $x,A $y):int=>$x->v<=>$y->v); foreach($a as $o)echo get_class($o),$o->v," ";
--EXPECT--
B0 B1 B2 B3 B4 B5 B6 A7 A8 A9 A10 A11 A12 A13 A14 A15 A16 A17 A18 A19 
