--TEST--
PCRE pattern-order columns preserve offsets, aliases, unmatched values, marks and errors
--FILE--
<?php
foreach (['', 'a', 'éab a ab ab ab ab ab'] as $subject) {
    preg_match_all('/(?<first>a)(b)?/u', $subject, $matches, PREG_OFFSET_CAPTURE | PREG_UNMATCHED_AS_NULL);
    $matches[1][] = 'copy';
    echo json_encode([$matches['first'], $matches[2]]), "\n";
}
preg_match_all('/(a)(b)?/', '', $matches);
$matches[1][] = 'only';
echo json_encode($matches), "\n";
preg_match_all('/a(*MARK:red)|b(*MARK:blue)/', 'bab', $matches);
echo json_encode($matches), "\n";
preg_match_all('/(a)?/u', 'éa', $matches, PREG_SET_ORDER | PREG_OFFSET_CAPTURE, -1);
echo json_encode($matches), "\n";
var_dump(preg_match_all('/./u', "\xff", $matches), preg_last_error() === PREG_BAD_UTF8_ERROR);
ini_set('pcre.backtrack_limit', '1');
var_dump(preg_match_all('/(a+)+$/', str_repeat('a', 50).'b', $matches), preg_last_error() === PREG_BACKTRACK_LIMIT_ERROR);
?>
--EXPECT--
[[],[]]
[[["a",0]],[[null,-1]]]
[[["a",2],["a",5],["a",7],["a",10],["a",13],["a",16],["a",19]],[["b",3],[null,-1],["b",8],["b",11],["b",14],["b",17],["b",20]]]
[[],["only"],[]]
{"0":["b","a","b"],"MARK":["blue","red","blue"]}
[[["a",2],["a",2]],[["",3]]]
bool(false)
bool(true)
bool(false)
bool(true)
