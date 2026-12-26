--TEST--
A yield by value snapshots a local until the next yield
--FILE--
<?php
class Token {
    function __destruct() { echo "released\n"; }
}
function values(&$input) {
    $local = new Token;
    yield $local;
    unset($local);
    echo "next\n";
    yield $input;
    yield $input;
}
$input = [1];
$g = values($input);
$g->current();
$g->next();
echo "resumed\n";
$input[] = 2;
echo implode(',', $g->current()), "\n";
$g->next();
echo implode(',', $g->current()), "\n";
function missing() {
    yield
        $unassigned;
}
set_error_handler(function ($severity, $message, $file, $line) {
    echo $message, " at ", $line, "\n";
});
var_dump(missing()->current());
restore_error_handler();
?>
--EXPECT--
next
released
resumed
1
1,2
Undefined variable $unassigned at 24
NULL
