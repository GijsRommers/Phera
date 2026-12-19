--TEST--
Borrowed string calls preserve encoding changes, argument errors and namespace binding
--FILE--
<?php
namespace Strings;
function parts($s, $i, $n) {
    return mb_strlen($s) . ':' . bin2hex(mb_substr($s, $i, $n)) . ':' . bin2hex(mb_substr($s, $i));
}
foreach (['abcdef', 'é☃abc', '', 'A', "a\0b"] as $s) {
    echo parts($s, 1, 1), "\n";
    echo parts($s, -3, -1), "\n";
}
mb_internal_encoding('8bit');
echo parts('éabc', 1, 2), "\n";
mb_internal_encoding('UTF-8');
echo parts('éabc', 1, 2), "\n";
echo parts('abc', '1', null), "\n";
try { parts('abc', PHP_INT_MIN, 1); }
catch (\ValueError $e) { echo $e->getMessage(), "\n"; }
try { parts('abc', 0, PHP_INT_MIN); }
catch (\ValueError $e) { echo $e->getMessage(), "\n"; }
function readAgain(&$s, $i) {
    $out = mb_substr($s, $i, 1);
    $s = mb_substr($s, 0, $i);
    return $out . $s;
}
$s = 'hello';
echo readAgain($s, 2), ':', $s, "\n";
if (true) {
    function mb_strlen($s) { return 100; }
    function mb_substr($s, $i, $n = null) { return 'local'; }
}
echo parts('abc', 1, 1), "\n";
$s = 'abc';
echo mb_strlen($s), ':', mb_substr($s, 1), "\n";
--EXPECT--
6:62:6263646566
6:6465:646566
5:e29883:e29883616263
5:6162:616263
0::
0::
1::
1::41
3:00:0062
3:6100:610062
5:a961:a9616263
4:6162:616263
3:6263:6263
mb_substr(): Argument #2 ($start) must be between -9223372036854775807 and 9223372036854775807
mb_substr(): Argument #3 ($length) must be between -9223372036854775807 and 9223372036854775807
lhe:he
3:62:6263
100:local
