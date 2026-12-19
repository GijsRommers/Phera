--TEST--
word_payload_ownership: string/array/object lifetime, COW and identity across args, returns, references, destructor order at frame return, numeric-looking keys, interned vs dynamic strings through native calls
--FILE--
<?php
namespace PayloadProbe;
// Strings: by-value args are COW-separated; references share identity.
function takeStr(string $s): string { $s .= '-inner'; return $s; }
$s = 'base';
echo $s, '|', takeStr($s), "\n";

$a = 'shared';
$b = &$a;
$c = $a;
$c .= '-c';
echo $a, '|', $c, "\n";

// Arrays: by-value arg/return copies are separated from the source.
function takeArr(array $arr): array {
    $arr['top'] = 'changed';
    $arr['nested']['deep'] = 'changed';
    return $arr;
}
$arr = ['top' => 'orig', 'nested' => ['deep' => 'orig']];
$out = takeArr($arr);
echo json_encode($arr), "\n";
echo json_encode($out), "\n";
$out['extra'] = 1;
echo isset($arr['extra']) ? "leak\n" : "separate\n";

// Nested mutation by reference.
function drillDown(array &$a): void { $a['nested']['deep'] = 'drilled'; }
drillDown($arr);
echo $arr['nested']['deep'], "\n";
$ref = &$arr['nested']['deep'];
$ref = 'via-ref';
echo $arr['nested']['deep'], "\n";

// Objects: args and returns keep handle identity.
class Box { public function __construct(public string $tag = '') {} }
function passObj(Box $b): Box { $b->tag .= '!'; return $b; }
$box = new Box('b');
$back = passObj($box);
echo ($back === $box ? 'same' : 'copy'), '|', $box->tag, "\n";

// Destructor order at frame return.
class D {
    public function __construct(private string $n) {}
    public function __destruct() { echo "~$this->n\n"; }
}
function frame() {
    $x = new D('first');
    $y = new D('second');
    $z = new D('third');
    echo "body\n";
    return new D('ret');
}
$ret = frame();
echo "after\n";
unset($ret);

// Numeric-looking keys: only canonical decimal ints become int keys.
$keys = ['8' => 'i', '08' => 's', '0x1A' => 'h', ' 1' => 'w', '+1' => 'p', '1.5' => 'f', '-1' => 'n', '01' => 'z', '1e2' => 'e'];
var_export(array_keys($keys)); echo "\n";

// Interned literals vs dynamic strings through native calls.
$lit = 'abc';
$dyn = str_repeat('abc', 1);
echo strtoupper($lit), '|', strtoupper($dyn), "\n";
$rep = str_repeat('ab', 3);
echo $rep, '|', strlen($rep), "\n";
echo $lit . $dyn, '|', $lit, '|', $dyn, "\n";
echo substr($dyn . '-tail', 0, 3), "\n";
$p = 'keep';
$q = &$p;
strtoupper($p);
echo $p, "\n";
function borrowed($text, $needle, $offset, $replacement, $items) {
    $sub = substr($text, $offset, 4);
    $i = strpos($text, $needle, $offset);
    $mapped = str_replace($needle, $replacement, $text);
    return [$sub, $i, $mapped, in_array($text, $items, true)];
}
foreach (['abcdef', 'ab' . chr(0) . 'cdef', 'ab'] as $s) {
    $needle = 'b';
    $items = [$s];
    echo json_encode(borrowed($s, $needle, 1, $needle, $items)), "\n";
    $other = &$needle;
    echo json_encode(borrowed($s, $other, 1, 'z', $items)), "\n";
    unset($other);
}
function guarded($subject, &$needle, $offset) {
    $pos = strpos($subject, $needle, $offset);
    $trimmed = substr($subject, 1, 2);
    echo json_encode([$pos, $trimmed]), "\n";
}
$needle = 'ab';
for ($i = 0; $i < 3; ++$i) guarded('ababc', $needle, $i);
try { guarded('abc', $needle, 8); } catch (\ValueError $e) { echo $e->getMessage(), "\n"; }
if ($needle === 'ab') {
    function strpos($subject, $needle, $offset) { return 'override'; }
}
guarded('ababc', $needle, 1);
echo "done\n";
--EXPECT--
base|base-inner
shared|shared-c
{"top":"orig","nested":{"deep":"orig"}}
{"top":"changed","nested":{"deep":"changed"}}
separate
drilled
via-ref
same|b!
body
~first
~second
~third
after
~ret
array (
  0 => 8,
  1 => '08',
  2 => '0x1A',
  3 => ' 1',
  4 => '+1',
  5 => '1.5',
  6 => -1,
  7 => '01',
  8 => '1e2',
)
ABC|ABC
ababab|6
abcabc|abc|abc
abc
keep
["bcde",1,"abcdef",true]
["bcde",1,"azcdef",true]
["b\u0000cd",1,"ab\u0000cdef",true]
["b\u0000cd",1,"az\u0000cdef",true]
["b",1,"ab",true]
["b",1,"az",true]
[0,"ba"]
[2,"ba"]
[2,"ba"]
strpos(): Argument #3 ($offset) must be contained in argument #1 ($haystack)
[2,"ba"]
done
