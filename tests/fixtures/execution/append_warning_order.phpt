--TEST--
Compound concatenation warns once per array before committing the new value
--FILE--
<?php
function appendWithWarning($value, $part, $throw = false) {
    $count = 0;
    set_error_handler(function ($severity, $message) use (&$count, &$value, $throw) {
        echo ++$count, " ", $message, " (", gettype($value), ")\n";
        $value = "changed";
        if ($throw) {
            throw new Exception("stop");
        }
        return true;
    });
    try {
        $value .= $part;
    } catch (Exception $e) {
        echo $e->getMessage(), "\n";
    } finally {
        restore_error_handler();
    }
    var_dump($value);
}
appendWithWarning(42, []);
appendWithWarning("42", []);
appendWithWarning([], []);
appendWithWarning(42, [], true);
--EXPECT--
1 Array to string conversion (integer)
string(7) "42Array"
1 Array to string conversion (string)
string(7) "42Array"
1 Array to string conversion (array)
2 Array to string conversion (string)
string(10) "ArrayArray"
1 Array to string conversion (integer)
stop
string(7) "changed"
