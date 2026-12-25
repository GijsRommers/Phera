<?php
$fib = function ($n) use (&$fib) { static $memo = []; return $memo[$n] ??= $n < 2 ? $n : $fib($n - 1) + $fib($n - 2); };
function counter() { static $o = null; $o ??= new ArrayObject; $o[] = count($o); return $o; }
$fib(5); counter(); $copy = clone $fib;
Phera\snapshot();
$n = $_GET['n'];
if ($n) echo $fib(10 + $n), ' ', $copy(3), ' '; if ($n == 2) { counter(); counter(); } if ($n == 3) { $fib = null; }
echo count(counter()), ' ', json_encode((new ReflectionFunction($copy))->getStaticVariables()['memo']), ' ', spl_object_id(counter());
