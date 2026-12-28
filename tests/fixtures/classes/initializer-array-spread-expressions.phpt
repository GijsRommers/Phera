--TEST--
Array unpacking in constant expressions preserves branches, casts and append failures
--FILE--
<?php
const OPTIONS = ['key' => [7 => 'value']];
const MODE = 'enabled';
class Rules {
    const ID = '5';
    const SELECTED = [
        ...(MODE == 'enabled' ? OPTIONS['key'] : self::MISSING),
        ...(self::ID > 3 ? [self::ID] : []),
        ...(array) self::ID,
        ...(array) null,
        ...[...[], 'end' => (int) self::ID],
    ];
    const OVERFLOW = [PHP_INT_MAX => 'occupied', ...self::SELECTED];
    const BAD = [...self::LATER];
    const LATER = 'bad';
}
var_dump(Rules::SELECTED);
foreach (['OVERFLOW', 'BAD'] as $name) {
    try { var_dump(Rules::{$name}); }
    catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
--EXPECT--
array(4) {
  [0]=>
  string(5) "value"
  [1]=>
  string(1) "5"
  [2]=>
  string(1) "5"
  ["end"]=>
  int(5)
}
Error: Cannot add element to the array as the next element is already occupied
Error: Only arrays can be unpacked in constant expression
