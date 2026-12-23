--TEST--
foreach by reference over a missing variable
--FILE--
<?php
// foreach by reference over nothing.
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });
class Holder { public static $shared; public readonly array $fixed; }
function local() {
    foreach ($missing as &$value) {}
    var_dump(isset($missing)); $copy = $missing;
    $null = null; foreach ($null as &$value) {}
    $object = new stdClass; foreach ($object->missing as &$value) {} var_dump($object);
    foreach ($array['k'] as &$value) {} var_dump($array);
}
local();
foreach ($global as &$value) {} var_dump(array_key_exists('global', $GLOBALS));
foreach ($GLOBALS['other'] as &$value) {} var_dump(array_key_exists('other', $GLOBALS));
foreach (Holder::$shared as &$value) {} var_dump(Holder::$shared);
--EXPECT--
warning: Undefined variable $missing
warning: foreach() argument must be of type array|object, null given
bool(false)
warning: Undefined variable $missing
warning: foreach() argument must be of type array|object, null given
warning: foreach() argument must be of type array|object, null given
object(stdClass)#2 (1) {
  ["missing"]=>
  NULL
}
warning: foreach() argument must be of type array|object, null given
array(1) {
  ["k"]=>
  NULL
}
warning: Undefined variable $global
warning: foreach() argument must be of type array|object, null given
bool(false)
warning: foreach() argument must be of type array|object, null given
bool(true)
warning: foreach() argument must be of type array|object, null given
NULL
