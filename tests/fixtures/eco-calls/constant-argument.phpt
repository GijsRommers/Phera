--TEST--
A constant used as a call argument is resolved at the call site and in argument order
--FILE--
<?php
function first() { echo "first\n"; return 'one'; }
function lastArg() { echo "last\n"; return 'three'; }
function joinParts($a, $b, $c) { return "$a:$b:$c"; }
function build() {
    return joinParts(first(), DYNAMIC_PART, lastArg());
}
try { echo build(), "\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; }
define('DYNAMIC_PART', 'two');
echo build(), "\n";
?>
--EXPECT--
first
Undefined constant "DYNAMIC_PART"
first
last
one:two:three
