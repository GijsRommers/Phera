--TEST--
Packed comparisons, read-only concatenation sources and cell reuse during destructors
--FILE--
<?php
function compareWord($n, $other) {
    $bits = 0;
    if ($n < 4194303) $bits += 1;
    if ($n >= 4194304) $bits += 2;
    if ($n === $other) $bits += 4;
    if ($n !== $other) $bits += 8;
    if ($n == $other) $bits += 16;
    if ($n < $other) $bits += 32;
    return $bits;
}
foreach ([[-1,0],[4194302,4194303],[4194303,4194303.0],[4194304,'4194304'],
          [PHP_INT_MAX,PHP_INT_MAX],[PHP_INT_MIN,1],[NAN,NAN],[-0.0,0.0],
          ['ab','a'.'b'],[null,null],[[1],[1]]] as [$a,$b]) {
    echo compareWord($a, $b), ' ';
}
echo "\n";
function appendWord(&$a, $b) {
    $a .= $b;
    $copy = $a;
    $text = "$a/$b/$a";
    $a .= $a;
    return [$text,$copy,$a];
}
foreach (['', 0, -42, PHP_INT_MIN, "b\0c"] as $b) {
    $x = "a";
    $alias =& $x;
    echo json_encode(appendWord($alias, $b)), "\n";
}
class Label {
    public function __construct(public $tag) {}
    public function __toString() { echo "convert $this->tag\n"; return "[$this->tag]"; }
    public function __destruct() { echo "release $this->tag\n"; }
}
function writeSlots() {
    $n = null;
    $alias =& $n;
    for ($i = 0; $i < 3; ++$i) {
        $old = $alias ?? 'empty';
        $n = new Label($i);
        $text = "$old:$n";
        $a = ['k' => $text];
        $b = $a;
        $a += ['k' => 'different', 'extra' => $i];
        echo json_encode([$a,$b]), "\n";
        unset($old);
    }
}
writeSlots();
--EXPECT--
41 41 24 26 22 41 8 21 22 21 22 
["a\/\/a","a","aa"]
["a0\/0\/a0","a0","a0a0"]
["a-42\/-42\/a-42","a-42","a-42a-42"]
["a-9223372036854775808\/-9223372036854775808\/a-9223372036854775808","a-9223372036854775808","a-9223372036854775808a-9223372036854775808"]
["ab\u0000c\/b\u0000c\/ab\u0000c","ab\u0000c","ab\u0000cab\u0000c"]
convert 0
[{"k":"empty:[0]","extra":0},{"k":"empty:[0]"}]
convert 0
convert 1
[{"k":"[0]:[1]","extra":1},{"k":"[0]:[1]"}]
release 0
convert 1
convert 2
[{"k":"[1]:[2]","extra":2},{"k":"[1]:[2]"}]
release 1
release 2
