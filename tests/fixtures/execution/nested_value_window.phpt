--TEST--
Nested returns preserve null arguments, conversions, warning reentry and destruction order
--FILE--
<?php
function makeValue($tag, $n = 2, $tail = '!') {
    echo "$tag ";
    return $n === null ? 'null' : (string)($n + .5) . $tail;
}
function forwardValue($tag, $n = 2) {
    return makeValue($tag, $n);
}
function combine($a, $b, $c = 'default') {
    return $a . '|' . $b . '|' . $c;
}
function outerValue($n) {
    return combine(forwardValue('first', $n), forwardValue('second'));
}
function convert($n) {
    $v = $n + .5;
    $ref =& $v;
    return $ref;
}
function takeInt(int $n) {
    return $n;
}
foreach ([3, null, 0] as $n) {
    echo outerValue($n), "\n";
}

set_error_handler(function ($severity, $message) {
    echo "$severity $message\n";
    echo outerValue(4), "\n";
    return true;
});
echo takeInt(convert(6)), "\n";
function failAfter($n) {
    try {
        echo combine(makeValue('before'), $n / 0), "\n";
    } catch (DivisionByZeroError $e) {
        echo $e->getMessage(), "\n";
    }
    return (bool) ($n + NAN);
}
var_dump(failAfter(2));
restore_error_handler();

class Token {
    function __construct(public $tag) {}
    function __toString() {
        echo "cast $this->tag\n";
        return forwardValue('inner', 7);
    }
    function __destruct() {
        echo "drop $this->tag\n";
    }
}
function joinTokens($first, $second) {
    return [$first . $second] + [1 => 'end'];
}
var_dump(joinTokens(new Token('a'), new Token('b')));
--EXPECT--
first second 3.5!|2.5!|default
first second null|2.5!|default
first second 0.5!|2.5!|default
8192 Implicit conversion from float 6.5 to int loses precision
first second 4.5!|2.5!|default
6
before Division by zero
2 unexpected NAN value was coerced to bool
first second 4.5!|2.5!|default
bool(true)
cast a
inner cast b
inner drop a
drop b
array(2) {
  [0]=>
  string(8) "7.5!7.5!"
  [1]=>
  string(3) "end"
}
