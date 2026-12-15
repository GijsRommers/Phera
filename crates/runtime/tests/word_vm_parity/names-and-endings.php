<?php
// Names made at run time, errors thrown by a `return`, warnings before the
// output of a built-in, arrays that contain themselves, the order in which
// values die, and the trace of a destructor PHP itself calls.

class Node
{
    public static $count = 1;
    public ?self $next = null;

    public function __construct(public string $name)
    {
    }

    public function __destruct()
    {
        echo "~{$this->name}\n";
    }
}

// A name that is not a string.
$null = null;
try {
    echo Node::$$null;
} catch (Error $error) {
    echo $error->getMessage(), "\n";
}

// `self` in a property type means the declaring class, also from outside.
$first = new Node('first');
$first->next = new Node('second');
try {
    $first->next = new stdClass();
} catch (TypeError $error) {
    echo $error->getMessage(), "\n";
}

// A result nobody uses dies before the variables of its function.
function unused(): Node
{
    $local = new Node('local');
    return new Node('result');
}
unused();
echo "called\n";

// PHP has left the `try` by the time `return` looks at the variable.
function handler(int $level, string $message): never
{
    throw new ErrorException($message);
}

function returns()
{
    try {
        return $missing;
    } catch (Throwable) {
        return 'caught inside';
    }
}

set_error_handler('handler');
try {
    echo returns(), "\n";
} catch (Throwable $error) {
    echo 'caught outside: ', $error->getMessage(), "\n";
}
restore_error_handler();

// The warning comes first.
printf("%s and %d\n", [], 3);
print_r(NAN);
echo "\n";

// An array that contains itself, and a copy of it.
$array = [];
$array[] = &$array;
$copy = $array;
unset($array);
$changed = $copy;
$changed[0] = 123;
print_r($copy);
print_r($changed);

// A parameter of the wrong type is still in the trace.
function only_arrays($value): array
{
    return $value;
}
try {
    only_arrays(7);
} catch (TypeError $error) {
    echo $error->getMessage(), "\n", $error->getTraceAsString(), "\n";
}

class Last
{
    public function __destruct()
    {
        echo (new Exception())->getTraceAsString(), "\n";
    }
}
$last = new Last();
echo "end\n";
