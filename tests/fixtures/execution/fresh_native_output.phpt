--TEST--
Native output calls commit fresh and overlapping locals once and preserve inputs on decline
--FILE--
<?php
namespace FirstOutput;
function probe($subject, $pattern) {
    $ok = preg_match($pattern, $subject, $matches);
    $snapshot = $matches;
    $alias =& $matches;
    $again = preg_match('/b/', $subject, $matches);
    echo json_encode([$ok, $snapshot, $again, $alias]), "\n";
}
function overlap($subject, $pattern) {
    $copy = $subject;
    preg_match('/(a)/', $subject, $subject);
    preg_match($pattern, $copy, $pattern);
    echo json_encode([$subject, $copy, $pattern]), "\n";
}
function retry($subject, $pattern) {
    $matches = ['old'];
    $ok = preg_match($pattern, $subject, $matches);
    echo json_encode([$ok, $matches, preg_last_error()]), "\n";
}
function wrap($p) { return '/(' . $p . ')/'; }
function nested($s) {
    $ok = preg_match(wrap('b'), $s, $out);
    echo json_encode([$ok, $out]), "\n";
}
probe('ab', '/(a)/');
probe('ac', '/b/');
overlap('ab', '/b/');
nested('ab');
set_error_handler(function () { echo "warning\n"; return true; });
retry('ab', '/[/');
restore_error_handler();
retry('ab', '/(a)/');
--EXPECT--
[1,["a","a"],1,["b"]]
[0,[],0,[]]
[["a","a"],"ab",["b"]]
[1,["b","b"]]
warning
[false,["old"],1]
[1,["a","a"],0]
