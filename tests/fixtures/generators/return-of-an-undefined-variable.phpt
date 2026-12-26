--TEST--
A generator that returns an undefined variable ends, also with an error handler
--FILE--
<?php
set_error_handler(function ($number, $message) {
    echo "[$message]\n";
    return true;
});
function plain() {
    yield 1;
    return $missing;
}
function outer() {
    $result = yield from plain();
    var_dump($result);
    return $other;
}
function caught() {
    try {
        yield 1;
        return $missing;
    } finally {
        echo "finally\n";
    }
}
foreach (['plain', 'outer', 'caught'] as $name) {
    echo "== $name\n";
    $generator = $name();
    foreach ($generator as $key => $value) {
        echo "$key => $value\n";
    }
    var_dump($generator->valid(), $generator->getReturn());
    $generator = $name();
    while ($generator->valid()) {
        echo $generator->current(), "\n";
        $generator->next();
    }
    var_dump($generator->getReturn());
}
set_error_handler(function ($number, $message) {
    throw new Exception($message);
});
foreach (['plain', 'outer', 'caught'] as $name) {
    $generator = $name();
    try {
        foreach ($generator as $value) {
            echo "$value\n";
        }
    } catch (Exception $error) {
        echo $error->getMessage(), "\n";
    }
    var_dump($generator->valid());
}
--EXPECT--
== plain
0 => 1
[Undefined variable $missing]
bool(false)
NULL
1
[Undefined variable $missing]
NULL
== outer
0 => 1
[Undefined variable $missing]
NULL
[Undefined variable $other]
bool(false)
NULL
1
[Undefined variable $missing]
NULL
[Undefined variable $other]
NULL
== caught
0 => 1
[Undefined variable $missing]
finally
bool(false)
NULL
1
[Undefined variable $missing]
finally
NULL
1
Undefined variable $missing
bool(false)
1
Undefined variable $missing
bool(false)
1
finally
Undefined variable $missing
bool(false)
