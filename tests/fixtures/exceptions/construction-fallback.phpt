--TEST--
Native Throwable construction captures before sends and converts arguments only once
--INI--
zend.exception_ignore_args=0
--FILE--
<?php
class Custom extends Exception {
    public function __construct($s) {
        echo "custom\n";
        parent::__construct($s, 12);
    }
}
class OpenError extends Error {
    public $message = 'initial';
    public $code = 9;
    public string $file = '';
    public int $line = 0;
}
class Message {
    function __toString() {
        echo "convert\n";
        return 'text';
    }
}
function make($class, $message) {
    return new $class($message);
}
$previous = make(Custom::class, 'one');
$open = make(OpenError::class, new Message);
$next = new LogicException('two', 4, $previous);
foreach ([$previous, $open, $next] as $e) {
    echo $e->getMessage(), ' ', $e->getCode(), ' ', $e->getLine(), ' ', (int)($e->getFile() === __FILE__), "\n";
}
var_dump($next->getPrevious() === $previous);
try {
    $other = new stdClass;
    new Exception('bad', 1, $other);
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
function build(&$argument) {
    return new RuntimeException($argument = 'after');
}
$name = 'before';
$built = build($name);
var_dump($built->getTrace()[0]['args'][0], $built->getMessage(), $name);
$evaluated = make(RuntimeException::class, new Message);
echo $evaluated->getMessage(), "\n";
--EXPECT--
custom
convert
one 12 21 1
text 9 21 1
two 4 25 1
bool(true)
Exception::__construct(): Argument #3 ($previous) must be of type ?Throwable, stdClass given
string(6) "before"
string(5) "after"
string(5) "after"
convert
text
