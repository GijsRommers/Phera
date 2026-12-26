--TEST--
Arrays unpacked into max(), sprintf() and other built-in functions
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
try{strlen(...[[1]]);}catch(TypeError $e){echo $e->getMessage(),"\n",$e->getTraceAsString(),"\n";}
try{strlen(...[1,2]);}catch(Error $e){echo $e->getMessage(),"\n";}
try{str_repeat(...["a"]);}catch(Error $e){echo $e->getMessage(),"\n";}
echo str_repeat(...["ab","3"]),strlen(...[12345]),"\n";
echo strlen(...[null]),"\n";
--EXPECT--
strlen(): Argument #1 ($string) must be of type string, array given
#0 FILE(3): strlen(Array)
#1 {main}
strlen() expects exactly 1 argument, 2 given
str_repeat() expects exactly 2 arguments, 1 given
ababab5

Deprecated: strlen(): Passing null to parameter #1 ($string) of type string is deprecated in FILE on line 7
0
