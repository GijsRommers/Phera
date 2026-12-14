--TEST--
mb_split() reflection, weak coercion and argument errors
--FILE--
<?php
$r = new ReflectionFunction('mb_split');
foreach ($r->getParameters() as $p) {
    echo $p->getName(), ' ', $p->getType();
    if ($p->isDefaultValueAvailable()) echo ' = ', $p->getDefaultValue();
    echo "\n";
}
echo $r->getReturnType(), "\n";
foreach ([[], ['a'], ['a','b',1,2], [[], 's'], ['a', []], ['a','b',[]], [1, 123, '2']] as $args) {
    try {var_dump(mb_split(...$args));} catch (Throwable $e) {echo get_class($e),' ', $e->getMessage(), "\n";}
}
--EXPECT--
pattern string
string string
limit int = -1
array|false
ArgumentCountError mb_split() expects at least 2 arguments, 0 given
ArgumentCountError mb_split() expects at least 2 arguments, 1 given
ArgumentCountError mb_split() expects at most 3 arguments, 4 given
TypeError mb_split(): Argument #1 ($pattern) must be of type string, array given
TypeError mb_split(): Argument #2 ($string) must be of type string, array given
TypeError mb_split(): Argument #3 ($limit) must be of type int, array given
array(2) {
  [0]=>
  string(0) ""
  [1]=>
  string(2) "23"
}
