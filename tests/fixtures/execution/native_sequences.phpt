--TEST--
Native sequences keep live values through branches, alias writes, type failures and a late binding
--FILE--
<?php
namespace ForwardRegion;

function part($s, $i, $other) {
    $char = mb_substr($s, $i, 1);
    if ($char === '!') return 'bang';
    if ($char === '?') return 'question';
    if ($other) return $char;
    $tail = mb_substr($s, $i);
    $trimmed = trim($tail);
    $n = mb_strlen($trimmed);
    return "$char|$trimmed|$n";
}
function through(&$out, $s, $i) {
    $out = mb_substr($s, $i);
    $out = strtoupper($out);
    return mb_strlen($out);
}
function resume($s, $second) {
    $v = trim($s);
    $t = strtoupper($second);
    return "$v/$t";
}
function bindLater($s, $stop) {
    $t = trim($s);
    if ($stop) return $t;
    return strtolower($t);
}
for ($i=0; $i<3; ++$i) {
    foreach (['!x','?y'," hé ","☺A", '0', ''] as $s) echo part($s, 0, false), "\n";
    echo part("éx", -1, true), "\n";
}
$slot = 'old';
$alias =& $slot;
echo through($alias, "ébc", '1'), ":", $slot, "\n";
echo resume(" a ", "b"), "\n";
try { resume(" c ", []); } catch (\TypeError $e) { echo $e->getMessage(), "\n"; }
echo bindLater(" ABC ", true), "\n";
if (true) { function strtolower($s) { echo "called\n"; return "shadow:$s"; } }
echo bindLater(" DEF ", false), "\n";
--EXPECT--
bang
question
 |hé|2
☺|☺A|2
0|0|1
||0
x
bang
question
 |hé|2
☺|☺A|2
0|0|1
||0
x
bang
question
 |hé|2
☺|☺A|2
0|0|1
||0
x
2:BC
a/B
strtoupper(): Argument #1 ($string) must be of type string, array given
ABC
called
shadow:DEF
