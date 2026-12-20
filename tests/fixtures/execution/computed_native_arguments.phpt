--TEST--
Computed native arguments borrow cleanly when built inline from concatenation and casts
--FILE--
<?php
namespace ComputedNative;

function width($s) {
    return mb_strlen((string)$s);
}
function tailOf($s) {
    return mb_substr($s . '!', 1);
}
function firstWord($s, &$out) {
    $ok = preg_match('/^(?<w>[a-z]+)/i', $s . '9', $out);
    if ($ok) $out['len'] = mb_strlen($out[0] . '!');
    return $ok;
}
function lateWidth($s) {
    return mb_strlen((string)$s);
}
foreach (["héllo", "a\0b", '', '☺☺', '42', 7] as $s) {
    echo width($s), '|', json_encode(tailOf((string)$s)), "\n";
}
$out = ['old'];
$alias =& $out;
for ($i = 0; $i < 2; ++$i) {
    $ok = firstWord('ab' . $i, $out);
    echo json_encode([$ok, $alias]), "\n";
    $alias = 'changed';
    echo json_encode($out), "\n";
}
function matchComputed($part, $subject, &$out) {
    return preg_match('/^' . $part . '/', $subject, $out);
}
foreach (['ab','x','a'] as $part) {
    echo matchComputed($part, 'abc', $alias), '|', json_encode($out), "\n";
}
class Cell { public $text = 'seed'; }
function boundOutput(Cell $c, $s) {
    $ok = preg_match('/(\d+)/', $s . '9', $c->text);
    return [$ok, $c->text];
}
echo json_encode(boundOutput(new Cell, 'v7')), "\n";
set_error_handler(function ($level, $message) {
    echo 'fallback:', mb_strlen((string)$message), "\n";
    return true;
});
$m = ['stale'];
$ref =& $m;
var_dump(preg_match('/[/', 'x' . 'y', $ref));
echo json_encode($m), "\n";
restore_error_handler();
if (true) {
    function mb_strlen($s) { return 'shadow:' . \mb_strlen((string)$s); }
}
echo lateWidth('abc'), '|', width('abc'), '|', \mb_strlen('abc'), "\n";
class Dropping {
    public function __destruct() { echo "drop\n"; }
}
function replace($s) {
    $cell = new Dropping;
    $cell = mb_substr($s . '!', 0, 2);
    echo $cell, "\n";
}
replace('go');
--EXPECT--
5|"\u00e9llo!"
3|"\u0000b!"
0|""
2|"\u263a!"
2|"2!"
1|"!"
[1,{"0":"ab","w":"ab","1":"ab","len":3}]
"changed"
[1,{"0":"ab","w":"ab","1":"ab","len":3}]
"changed"
1|["ab"]
0|[]
1|["a"]
[1,["79","79"]]
fallback:87
bool(false)
["stale"]
shadow:3|3|3
drop
go
