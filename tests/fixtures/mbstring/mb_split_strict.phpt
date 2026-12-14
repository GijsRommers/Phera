--TEST--
mb_split() strict argument types and named arguments
--FILE--
<?php
declare(strict_types=1);
foreach ([[1, 'abc'], ['a', 1], ['a', 'abc', '2']] as $args) {
    try {
        mb_split(...$args);
    } catch (TypeError $e) {
        echo $e->getMessage(), "\n";
    }
}
var_dump(mb_split(string: "a b c", pattern: "\\s+", limit: 2));
--EXPECT--
mb_split(): Argument #1 ($pattern) must be of type string, int given
mb_split(): Argument #2 ($string) must be of type string, int given
mb_split(): Argument #3 ($limit) must be of type int, string given
array(2) {
  [0]=>
  string(1) "a"
  [1]=>
  string(3) "b c"
}
