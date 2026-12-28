--TEST--
Construction captures sensitive arguments and respects the trace settings at each read
--INI--
zend.exception_ignore_args=0
--FILE--
<?php
class Failure extends RuntimeException {}
function capture(#[SensitiveParameter] $token, &$name, $values, $obj) {
    $error = new Failure('failed');
    $name = 'after';
    $values[0] = 2;
    $obj->value = 3;
    return $error;
}
$name = 'before';
$obj = (object) ['value' => 1];
$failure = capture('secret', $name, [1], $obj);
ini_set('zend.exception_ignore_args', '1');
ini_set('zend.exception_string_param_max_len', '3');
echo $failure->getTraceAsString(), "\n";
$args = $failure->getTrace()[0]['args'];
var_dump($args[0]->getValue(), $args[1], $args[2][0], $args[3] === $obj, $args[3]->value);
$args[2][0] = 4;
var_dump($failure->getTrace()[0]['args'][2][0]);
$ignored = capture('second', $name, [5], $obj);
ini_set('zend.exception_ignore_args', '0');
var_dump(isset($ignored->getTrace()[0]['args']));
echo $ignored->getTraceAsString(), "\n";
--EXPECTF--
#0 %s(12): capture(Object(SensitiveParameterValue), 'bef...', Array, Object(stdClass))
#1 {main}
string(6) "secret"
string(6) "before"
int(1)
bool(true)
int(3)
int(1)
bool(false)
#0 %s(20): capture()
#1 {main}
