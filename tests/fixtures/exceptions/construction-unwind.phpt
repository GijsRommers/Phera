--TEST--
A rethrown Error retains its trace and arguments across nested finally blocks
--INI--
zend.exception_ignore_args=0
--FILE--
<?php
class Local {
    function __construct(private string $label) {}
    function __destruct() { echo "drop $this->label\n"; }
}
class Failure extends Error {}
function fail($arg) {
    $local = new Local('inner');
    throw new Failure('first');
}
function forward() {
    $local = new Local('outer');
    try {
        fail(new Local('argument'));
    } catch (Failure $e) {
        echo 'caught ', $e->getMessage(), "\n";
        throw $e;
    } finally {
        echo "inner finally\n";
    }
}
try {
    try {
        forward();
    } finally {
        echo "outer finally\n";
        throw new RuntimeException('next');
    }
} catch (RuntimeException $e) {
    $first = $e->getPrevious();
    echo get_class($first), ' ', $first->getLine(), ' ', $first->getTrace()[0]['function'], "\n";
    echo $first->getTraceAsString(), "\n";
}
unset($e, $first);
echo "done\n";
--EXPECTF--
drop inner
caught first
inner finally
drop outer
outer finally
Failure 9 fail
#0 %s(14): fail(Object(Local))
#1 %s(24): forward()
#2 {main}
drop argument
done
