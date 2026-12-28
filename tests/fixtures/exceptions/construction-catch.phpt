--TEST--
A catch tests classes in order and binds through an existing reference
--INI--
zend.exception_ignore_args=0
--FILE--
<?php
class MissingRow extends RuntimeException {}
function lookup($key) {
    throw new MissingRow($key);
}
spl_autoload_register(function ($name) { echo "unexpected load: $name\n"; });
$alias =& $caught;
foreach (['a', 'b'] as $name) {
    try {
        lookup($name);
    } catch (RuntimeException | LogicException $caught) {
        echo $alias->getMessage(), ' ', $alias->getTrace()[0]['args'][0], "\n";
    } finally {
        echo "finally\n";
    }
}
try {
    lookup('c');
} catch (DoesNotExist | Error) {
    echo "wrong catch\n";
} catch (Exception | TypeError $caught) {
    echo $alias->getMessage(), "\n";
}
--EXPECT--
a a
finally
b b
finally
c
