--TEST--
A no-argument Error preserves its defaults, live parameter values, and object identities
--INI--
zend.exception_ignore_args=0
--FILE--
<?php
class MissingValue extends Error {
    protected $message = 'missing';
    protected $code = 17;
}
function makeError(&$name, $values, $obj) {
    $name = 'current';
    $error = new MissingValue;
    $name = 'changed';
    $values[0] = 2;
    $obj->value = 3;
    return $error;
}
$name = 'original';
$obj = (object) ['value' => 1];
$error = makeError($name, [1], $obj);
echo $error->getMessage(), ' ', $error->getCode(), "\n";
$args = $error->getTrace()[0]['args'];
var_dump($name, $args[0], $args[1][0], $args[2] === $obj, $args[2]->value);
$args[1][0] = 4;
var_dump($error->getTrace()[0]['args'][1][0]);
--EXPECT--
missing 17
string(7) "changed"
string(7) "current"
int(1)
bool(true)
int(3)
int(1)
