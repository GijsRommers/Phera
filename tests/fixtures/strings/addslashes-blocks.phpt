--TEST--
addslashes preserves binary data across blocks, dense escapes and shared strings
--FILE--
<?php
$raw = "\0'\"\\\xff";
$quoted = "\\0\\'\\\"\\\\\xff";
foreach ([0, 1, 11, 12, 15, 16, 29, 30, 31, 32, 63, 64, 4095] as $n) {
    $prefix = str_repeat("x", $n);
    $input = $prefix . $raw . $prefix;
    $escaped = addslashes($input);
    if ($escaped !== $prefix . $quoted . $prefix) {
        echo "bad escape at $n\n";
    }
    if (stripslashes($escaped) !== $input) {
        echo "bad round trip at $n\n";
    }
}
var_dump(addslashes(str_repeat($raw, 40)) === str_repeat($quoted, 40));
var_dump(addslashes(str_repeat("\0'\"\\", 40)) === str_repeat("\\0\\'\\\"\\\\", 40));
$plain = str_repeat("\xc3\xa9", 20);
$copy = addslashes($plain);
$copy[0] = "!";
echo bin2hex(substr($plain, 0, 2)), " ", strlen($copy), "\n";
var_dump(addslashes(""), addslashes(42));
--EXPECT--
bool(true)
bool(true)
c3a9 40
string(0) ""
string(2) "42"
