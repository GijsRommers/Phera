--TEST--
Appending plain and converted values preserves aliasing, diagnostics, and callback order
--FILE--
<?php
class Text {
    function __toString(): string { echo "cast\n"; return 'ok'; }
    function __destruct() { echo "drop\n"; }
}
function build($parts) {
    $out = '';
    foreach ($parts as $index => $part) {
        $out .= $index % 2 ? htmlspecialchars($part, ENT_QUOTES, 'UTF-8') : $part;
    }
    $copy = $out;
    $out .= $out;
    $ref =& $out;
    $out .= 0;
    echo "$copy | $ref\n";
}
build([PHP_INT_MIN, "é&'<>", -7]);
function concat($x) {
    $s = "prefix:$x!";
    $s .= new Text;
    echo "$s\n";
}
concat(0);
set_error_handler(function ($level, $msg) { echo $msg, "\n"; });
$s = 'b';
$s .= [];
echo $s, "\n";
restore_error_handler();
?>
--EXPECT--
-9223372036854775808é&amp;&#039;&lt;&gt;-7 | -9223372036854775808é&amp;&#039;&lt;&gt;-7-9223372036854775808é&amp;&#039;&lt;&gt;-70
cast
drop
prefix:0!ok
Array to string conversion
bArray
