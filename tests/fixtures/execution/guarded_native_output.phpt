--TEST--
Guarded native calls preserve borrowed inputs, output aliases, warnings and late overrides
--FILE--
<?php
namespace Probe;
function capture($s, $pattern) {
    $out = ['old'];
    $alias =& $out;
    for ($i = 0; $i < 3; ++$i) {
        $copy = $alias;
        $tail = mb_substr($s, $i);
        $ok = preg_match('/^(a+)/', $tail, $out);
        echo json_encode([$ok, $copy, $alias]), "\n";
        $ok = preg_match($pattern, $tail, $out);
        echo json_encode([$ok, $alias]), "\n";
    }
}
function aliasInput() {
    $s = 'abc';
    $alias =& $s;
    preg_match('/(b)/', $s, $s);
    echo json_encode($alias), "\n";
}
function late($value) {
    $m = null;
    $alias =& $m;
    preg_match('/x/', $value, $m);
    echo $alias, "\n";
}
capture('aab', '/b/');
aliasInput();
set_error_handler(function () { echo "warning\n"; return true; });
capture('aac', '/[/');
restore_error_handler();
class Holder {
    public string $text = "abc";
    public iterable $rows = [];
}
function writeOutput($input, &$out) {
    for ($i = 0; $i < 2; ++$i) {
        $ok = preg_match('/a/', $input, $out);
    }
    return $ok;
}
function typed(Holder $o, $input) {
    $out =& $o->text;
    try { writeOutput($input, $out); }
    catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
    try { preg_match('/a/', $input, $out); }
    catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
    try { \preg_match_all('/a/', $input, $out, 3); }
    catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
    var_dump(@preg_match('/[/', $input, $out), $o->text);
    $rows =& $o->rows;
    preg_match('/a/', $input, $rows);
    echo json_encode($o->rows), "\n";
}
typed(new Holder, 'ac');
if (true) {
    function preg_match($p, $s, &$out) { $out = "override $s"; return 1; }
}
late("x");
--EXPECT--
[1,["old"],["aa","aa"]]
[1,["b"]]
[1,["b"],["a","a"]]
[1,["b"]]
[0,["b"],[]]
[1,["b"]]
["b","b"]
[1,["old"],["aa","aa"]]
warning
[false,["aa","aa"]]
[1,["aa","aa"],["a","a"]]
warning
[false,["a","a"]]
[0,["a","a"],[]]
warning
[false,[]]
Cannot assign array to reference held by property Probe\Holder::$text of type string
Cannot assign array to reference held by property Probe\Holder::$text of type string
Cannot assign array to reference held by property Probe\Holder::$text of type string
bool(false)
string(3) "abc"
["a"]
override x
