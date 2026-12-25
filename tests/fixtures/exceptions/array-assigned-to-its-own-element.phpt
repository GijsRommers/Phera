--TEST--
A handler that throws for $a in $a[$key] = $a ends the assignment before it looks at the key
--FILE--
<?php
set_error_handler(function ($level, $message) {
    echo "<$message> ";
    if (str_ends_with($message, '$a')) throw new Exception("handler: $message");
    return true;
});
function constant_key() { $a[[]] = $a; }
function computed_key($x) { $a[$x ? [] : 1] = $a; }
function object_key($x) { $a[$x ? new ArrayObject : 1] = $a; }
function matched_key($x) { $a[match ($x) { $w, $x => [], default => 1 }] = $a; }
function variable_key($x) { $k = []; $a[$k] = $a; }
function coalesced($x) { $a[$x ? [] : 1] ??= $a; }
function used($x) { return $a[$x ? [] : 1] = $a; }
function nested($x) { $a[$x ? [] : 1][2] = $a; }
function good_key($x) { $a[$x] = $a; }
// The value of these comes after the key, or is part of the same step.
function other_value($x) { $b[$x ? [] : 1] = $a; }
function compound($x) { $a[$x ? [] : 1] .= $a; }
foreach (['constant_key', 'computed_key', 'object_key', 'matched_key', 'variable_key',
    'coalesced', 'used', 'nested', 'good_key', 'other_value', 'compound'] as $f) {
    echo "$f: ";
    try {
        $f(1);
        echo 'no exception';
    } catch (Throwable $e) {
        do echo get_class($e), ': ', $e->getMessage(), '; '; while ($e = $e->getPrevious());
    }
    echo "\n";
}
--EXPECT--
constant_key: <Undefined variable $a> Exception: handler: Undefined variable $a; 
computed_key: <Undefined variable $a> Exception: handler: Undefined variable $a; 
object_key: <Undefined variable $a> Exception: handler: Undefined variable $a; 
matched_key: <Undefined variable $w> <Undefined variable $a> Exception: handler: Undefined variable $a; 
variable_key: <Undefined variable $a> Exception: handler: Undefined variable $a; 
coalesced: <Undefined variable $a> Exception: handler: Undefined variable $a; 
used: <Undefined variable $a> Exception: handler: Undefined variable $a; 
nested: <Undefined variable $a> Exception: handler: Undefined variable $a; 
good_key: <Undefined variable $a> Exception: handler: Undefined variable $a; 
other_value: TypeError: Cannot access offset of type array on array; 
compound: <Undefined variable $a> Exception: handler: Undefined variable $a;
