<?php
function probe($pattern, $subject, $flags = 0, $offset = 0) {
    $result = preg_match($pattern, $subject, $m, $flags, $offset);
    var_dump($result, $m, preg_last_error());
}
foreach (["ascii", "é文", "a\xffb", ""] as $s) {
    foreach (['UTF-8', 'ISO-8859-1'] as $enc) {
        mb_internal_encoding($enc);
        var_dump(mb_strlen($s), bin2hex(mb_substr($s, -2, 1)));
    }
    probe('/(.)/u', substr($s, -2));
}
mb_internal_encoding('UTF-8');
foreach ([substr('zaa',1),mb_substr('文aa',1)] as $s) {
    probe('/^(?<!z)(aa)$/', $s);
    probe('/\A(aa)\z/', $s);
    probe('/(?<=z)a/', $s);
    probe('/(?<first>a)(b)?/', $s, PREG_OFFSET_CAPTURE|PREG_UNMATCHED_AS_NULL,-1);
    probe('/()/', $s);
    probe('/(b)?(a)/', $s);
    probe('/x/', $s, 0, 7);
}
class Prior {
    function __destruct() {echo "destroyed\n";}
}
$m = new Prior;
$alias =& $m;
var_dump(preg_match('/(ab)/', 'abc', $m), $alias);
$copy = $m;
$m[1][0] = 'z';
var_dump($copy,$alias);
preg_match('/x/', 'abc', $alias);
$m[] = 'new';
var_dump($alias);
$subject = 'abc';
set_error_handler(function () use (&$m, &$subject) {
    $subject = 'new';
    preg_match('/n/', $subject, $m);
    echo "handled\n";
    return true;
});
var_dump(preg_match('/[/', substr($subject,1), $m), $subject, $m);
restore_error_handler();
try {
    preg_match('/a/', 'a', $m, 1);
} catch (ValueError $e) {
    var_dump($e->getMessage(), $e->getTrace()[0]['function'], $m);
}
$owner = str_repeat('abcdefghij', 20);
$slice = substr($owner, 12, 150);
$inner = mb_substr($slice, 10, 90);
$owner[22] = '!';
$slice[10] = '?';
var_dump($inner, preg_match('/\A(?<!b)(.{65})/', $inner, $m), $m);
$inner[0] = 'X';
$m[1][0] = 'Y';
$m[0] .= '!';
var_dump($inner, $m, $owner[22], $slice[10]);
function readToken($input) {
    preg_match('/^([a-z]+)([0-9]+)?/', $input, $m);
    return $m;
}
$a = readToken('abc!');
$b =& $a[0];
$b = 'modified';
next($a);
$c = readToken('abc!');
var_dump($a, $c, key($a), key($c));
$tokens = [];
for ($i=0; $i<100; $i++) {
    $word = str_repeat(chr(65+($i%26)), 2 + ($i%29));
    $s = substr('!'.$word, 1);
    $t = mb_substr('!'.$word, 1);
    $s[0] = '#';
    if ($t !== $word) echo "mismatch\n";
    $tokens[] = $t;
}
echo md5(implode('', $tokens)), "\n";
