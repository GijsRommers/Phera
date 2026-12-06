--TEST--
An unread Throwable trace is visible through property reads, casts and serialization
--INI--
zend.exception_ignore_args=0
--FILE--
<?php
function makeFailure($class, $value) {
    try {
        throw new $class('failure');
    } catch (Throwable $failure) {
        return $failure;
    } finally {
        $value = 'changed';
    }
}
foreach ([Exception::class, Error::class] as $class) {
    $property = new ReflectionProperty($class, 'trace');
    $failure = makeFailure($class, 42);
    var_dump($property->getValue($failure)[0]['args']);
    $trace = $failure->getTrace();
    $trace[0]['args'][1] = 'local';
    var_dump($failure->getTrace()[0]['args'][1]);

    $failure = makeFailure($class, 43);
    var_dump(((array) $failure)["\0$class\0trace"][0]['args'][1]);
    $failure = makeFailure($class, 44);
    var_dump(unserialize(serialize($failure))->getTrace()[0]['args'][1]);

    $failure = makeFailure($class, 45);
    $property->setValue($failure, []);
    var_dump($failure->getTrace());
}
?>
--EXPECT--
array(2) {
  [0]=>
  string(9) "Exception"
  [1]=>
  int(42)
}
int(42)
int(43)
int(44)
array(0) {
}
array(2) {
  [0]=>
  string(5) "Error"
  [1]=>
  int(42)
}
int(42)
int(43)
int(44)
array(0) {
}
