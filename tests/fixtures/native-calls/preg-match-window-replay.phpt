--TEST--
preg_match releases old captures in order and supplies a native frame to the warning handler
--FILE--
<?php
class OldCapture {
    public function __destruct() { echo "drop before\n"; }
}
function capture($pattern, $subject, &$out) {
    return preg_match($pattern, $subject, $out);
}
$matches = [new OldCapture];
$alias = &$matches;
set_error_handler(function ($level, $message) {
    $trace = debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2);
    echo "$level ", $trace[1]['function'], " ", $message, "\n";
    return true;
});
foreach (['/x/', '/[/', '/(y)/', '/z/'] as $pattern) {
    var_dump(capture($pattern, 'y', $matches), $alias);
}
--EXPECT--
drop before
int(0)
array(0) {
}
2 preg_match preg_match(): Compilation failed: missing terminating ] for character class at offset 1
bool(false)
array(0) {
}
int(1)
array(2) {
  [0]=>
  string(1) "y"
  [1]=>
  string(1) "y"
}
int(0)
array(0) {
}
