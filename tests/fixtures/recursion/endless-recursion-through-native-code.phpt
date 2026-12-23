--TEST--
PHP code that calls itself through native code ends with an Error
--INI--
zend.max_allowed_stack_size=1M
--FILE--
<?php
// Each of these calls PHP code from native code, without an end. PHP throws in
// the function that is one too many, on its first line, and every function
// that called it can go on.
class Destructed {
    function __construct(public int $n) {}
    function __destruct() {
        $next = new Destructed($this->n + 1);
    }
}
class Magic implements ArrayAccess, Countable, JsonSerializable, IteratorAggregate {
    public $hooked {
        get => (new Magic)->hooked;
    }
    function __get($name) {
        return (new Magic)->$name;
    }
    function __set($name, $value) {
        $next = new Magic;
        $next->$name = $value;
    }
    function __isset($name) {
        return isset((new Magic)->$name);
    }
    function __unset($name) {
        $next = new Magic;
        unset($next->$name);
    }
    function __toString(): string {
        return (string) new Magic;
    }
    function __clone() {
        $next = clone new Magic;
    }
    function __serialize(): array {
        return [new Magic];
    }
    function offsetExists($offset): bool {
        return isset((new Magic)[$offset]);
    }
    function offsetGet($offset): mixed {
        return (new Magic)[$offset];
    }
    function offsetSet($offset, $value): void {
        $next = new Magic;
        $next[$offset] = $value;
    }
    function offsetUnset($offset): void {
        $next = new Magic;
        unset($next[$offset]);
    }
    function count(): int {
        return count(new Magic);
    }
    function jsonSerialize(): mixed {
        return new Magic;
    }
    function getIterator(): Iterator {
        return new ArrayIterator(iterator_to_array(new Magic));
    }
}
class Aggregate implements IteratorAggregate {
    function getIterator(): Traversable {
        return new Aggregate;
    }
}
function mapped($value) {
    return array_map('mapped', [$value]);
}
function sorted($a, $b) {
    $values = [2, 1];
    usort($values, 'sorted');
    return 0;
}
function replaced($match) {
    return preg_replace_callback('/a/', 'replaced', 'a');
}
function walked($value) {
    $values = [1]; array_walk($values, 'walked');
}
function iterated() {
    foreach (iterated() as $value) {
        yield $value;
    }
}
function reflected() {
    return (new ReflectionFunction('reflected'))->invoke();
}
function handled($level, $message) {
    set_error_handler('handled');
    return $undefined;
}

$object = new Magic;
$tests = [
    '__destruct' => function () { $object = new Destructed(1); $object = null; },
    '__get' => fn () => $object->missing,
    '__set' => function () use ($object) { $object->missing = 1; },
    '__isset' => fn () => isset($object->missing),
    '__unset' => function () use ($object) { unset($object->missing); },
    '__toString' => fn () => (string) $object,
    '__clone' => fn () => clone $object,
    '__serialize' => fn () => serialize($object),
    'property hook' => fn () => $object->hooked,
    'offsetExists' => fn () => isset($object[1]),
    'offsetGet' => fn () => $object[1],
    'offsetSet' => function () use ($object) { $object[1] = 1; },
    'offsetUnset' => function () use ($object) { unset($object[1]); },
    'count' => fn () => count($object),
    'jsonSerialize' => fn () => json_encode($object, depth: 1 << 30),
    'getIterator' => fn () => iterator_to_array($object),
    'getIterator, returned' => fn () => iterator_to_array(new Aggregate),
    'array_map' => fn () => mapped(1),
    'usort' => fn () => sorted(1, 2),
    'preg_replace_callback' => fn () => replaced([]),
    'array_walk' => fn () => walked(1),
    'generators' => fn () => iterated()->current(),
    'ReflectionFunction' => fn () => reflected(),
    'error handler' => function () { set_error_handler('handled'); return $undefined; },
];
foreach ($tests as $name => $test) {
    try {
        $test();
        echo "$name: no error\n";
    } catch (Error $error) {
        echo $name, ': ', get_class($error), ' on line ', $error->getLine(), "\n";
        $messages[$error->getMessage()] = true;
        unset($error);
    }
    while (set_error_handler(null)) {
        restore_error_handler();
        restore_error_handler();
    }
}
echo implode("\n", array_keys($messages)), "\n";
--EXPECT--
__destruct: Error on line 8
__get: Error on line 16
__set: Error on line 19
__isset: Error on line 23
__unset: Error on line 26
__toString: Error on line 30
__clone: Error on line 33
__serialize: Error on line 36
property hook: Error on line 13
offsetExists: Error on line 39
offsetGet: Error on line 42
offsetSet: Error on line 45
offsetUnset: Error on line 49
count: Error on line 53
jsonSerialize: Error on line 56
getIterator: Error on line 59
getIterator, returned: Error on line 64
array_map: Error on line 68
usort: Error on line 71
preg_replace_callback: Error on line 76
array_walk: Error on line 79
generators: Error on line 82
ReflectionFunction: Error on line 87
error handler: Error on line 90
Maximum call stack size of 999424 bytes (zend.max_allowed_stack_size - zend.reserved_stack_size) reached. Infinite recursion?
