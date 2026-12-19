--TEST--
A typed reference return reads the local before binding it and preserves array aliases
--FILE--
<?php
set_error_handler(function ($severity, $message) {
    throw new ErrorException($message);
});
function &untyped() { return $absent; }
function &any(): mixed { return $absent; }
function &typed(): ?string {
    try {
        return $missing;
    } catch (ErrorException $error) {
        echo 'inside: ', $error->getMessage(), "\n";
        $recovered = 'recovered';
        return $recovered;
    }
}
function &pass(array &$input): array { return $input; }
var_dump(untyped(), any(), typed());
$a = ['first'];
$b =& pass($a);
$b[] = 'second';
echo implode(',', $a), "\n";
--EXPECT--
inside: Undefined variable $missing
NULL
NULL
string(9) "recovered"
first,second
