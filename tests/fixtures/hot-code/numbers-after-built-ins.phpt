--TEST--
Numbers compared right after a built-in or an element by key, and destructors next to built-ins
--FILE--
<?php
// A built-in or an element by key, and right after it an op that finds plain
// numbers; and objects whose destructor prints, released next to built-ins.
const ROUNDS = 3000;

final class Loud {
    public function __construct(private string $name, public mixed $inner = null) {}
    public function __destruct() { echo "~{$this->name} "; }
}
final class Plain { public int $v = 1; }
final class Other { public int $v = 2; }

function compared(int $rounds): string {
    $counts = array_fill_keys(['same', 'not same', 'equal', 'less', 'big', 'big less', 'float', 'mixed', 'mixed equal', 'null', 'bool', 'if', 'if not', 'nan'], 0);
    $three = 3; $row = ['n' => 3, 'big' => 9007199254740993, 'f' => 1.5, 'zero' => 0, 'null' => null, 'nan' => NAN, 't' => true];
    $big = 9007199254740992; $half = 1.5; $threeFloat = 3.0; $none = null; $yes = true;
    for ($i = 0; $i < $rounds; $i++) {
        $text = $i % 2 ? 'abc' : 'ab';
        $a = strlen($text) === $three; $counts['same'] += $a ? 1 : 0;
        $a = strlen($text) !== $three; $counts['not same'] += $a ? 1 : 0;
        $a = count($row) == $row['n']; $counts['equal'] += $a ? 1 : 0;
        $a = $row['n'] < $three; $counts['less'] += $a ? 1 : 0;
        $a = $row['big'] === $big; $counts['big'] += $a ? 1 : 0;
        $a = $row['big'] > $big; $counts['big less'] += $a ? 1 : 0;
        $a = $row['f'] === $half; $counts['float'] += $a ? 1 : 0;
        $a = $row['n'] === $threeFloat; $counts['mixed'] += $a ? 1 : 0;
        $a = $row['n'] == $threeFloat; $counts['mixed equal'] += $a ? 1 : 0;
        $a = $row['null'] === $none; $counts['null'] += $a ? 1 : 0;
        $a = $row['t'] === $yes; $counts['bool'] += $a ? 1 : 0;
        $a = $row['nan'] === $row['nan']; $counts['nan'] += $a ? 1 : 0;
        if (strlen($text) === $three) { $counts['if']++; }
        if (!($row['zero'] === $three)) { $counts['if not']++; }
        if ($row['zero']) { $counts['if']++; } elseif ($row['n']) { $counts['if not']++; }
    }
    return json_encode($counts);
}
echo compared(ROUNDS), "\n";

function elements(int $rounds): string {
    $list = [5, 6, 7]; $grid = [[1, 2], [3, 4]]; $seen = 0; $keys = ['a' => 0, 'b' => 1, 'c' => 2]; $sum = [0, 0, 0.5]; $text = 'xyz'; $letters = '';
    for ($i = 0; $i < $rounds; $i++) {
        $at = $keys['b']; $seen += $list[$at];
        $at = $keys['a']; $seen += $grid[$at][$keys['b']];
        $at = $keys['c']; $sum[$at] += 1; $sum[$keys['a']] += strlen($text);
        $at = $keys['b']; $list[$at] = $i; $grid[$at][$keys['a']] = $i;
        $at = $keys['c']; $gone = $list; unset($gone[$at]); $seen += count($gone);
        $at = $keys['a']; $letter = $text[$at]; if ($i > $rounds - 4) { $letters .= $letter . ($list[$at + 9] ?? '-'); }
    }
    return json_encode([$seen, $list, $grid, $sum, $letters]);
}
echo elements(ROUNDS), "\n";

// The number of a freed object is the next one's.
function numbers_of_objects(int $rounds): string {
    $ok = 0; $order = 0; $kept = 0;
    for ($i = 0; $i < $rounds; $i++) {
        $a = new Plain; $id = spl_object_id($a); $a = null; $b = new Other;
        $ok += spl_object_id($b) === $id ? 1 : 0;
        $x = new Plain; $y = new Plain; $xId = spl_object_id($x); $yId = spl_object_id($y); $x = null; $y = null;
        $r = new Plain; $s = new Other; $order += spl_object_id($r) === $yId && spl_object_id($s) === $xId ? 1 : 0;
        $box = ['o' => new Plain]; $id = spl_object_id($box['o']); $n = count($box); $box['o'] = null; $c = new Other;
        $kept += spl_object_id($c) === $id && $n === count($box) ? 1 : 0;
        $r = $s = $c = $b = null;
    }
    return "$ok $order $kept";
}
echo numbers_of_objects(ROUNDS), "\n";

function released(int $rounds): void {
    for ($i = 0; $i < $rounds; $i++) {
        $loud = $i % 1000 >= 998;
        $o = $loud ? new Loud("null$i") : new Plain; $id = spl_object_id($o); $n = strlen("$id");
        $o = null; if ($loud) { echo "after null\n"; }
        $o = $loud ? new Loud("over$i") : new Plain; $same = spl_object_id($o) === $id && $n > 0;
        $o = $i; if ($loud) { echo "after overwrite ", $same ? 'same' : 'other', "\n"; }
        $o = $loud ? new Loud("unset$i") : new Plain; $name = get_class($o);
        unset($o); if ($loud) { echo "after unset $name\n"; }
        $o = $loud ? new Loud("one$i") : new Plain; $p = $loud ? new Loud("two$i") : new Plain; $both = spl_object_id($o) !== spl_object_id($p);
        $o = null; $p = null; if ($loud) { echo "after two\n"; }
    }
}
released(ROUNDS);

function released_from_arrays(int $rounds): void {
    $box = ['keep' => 1];
    for ($i = 0; $i < $rounds; $i++) {
        $loud = $i % 1000 >= 998;
        $box['o'] = $loud ? new Loud("null$i") : new Plain; $id = spl_object_id($box['o']); $n = count($box);
        $box['o'] = null; if ($loud) { echo "after null $n\n"; }
        $box['o'] = $loud ? new Loud("over$i") : new Plain; $has = isset($box['o']);
        $box['o'] = $i; if ($loud) { echo "after overwrite ", $has ? 'set' : 'unset', "\n"; }
        $box['o'] = $loud ? new Loud("unset$i") : new Plain; $has = array_key_exists('o', $box);
        unset($box['o']); if ($loud) { echo "after unset ", $has ? 'set' : 'unset', count($box), "\n"; }
        $pair = [$loud ? new Loud("one$i") : 1, $loud ? new Loud("two$i", new Loud("inner$i")) : 2]; $n = count($pair);
        $pair = null; if ($loud) { echo "after pair $n\n"; }
        $o = $loud ? new Loud("shared$i") : new Plain; $copy = ['o' => $o]; $n = spl_object_id($copy['o']) === spl_object_id($o);
        $o = null; if ($loud) { echo "still there "; }
        $copy['o'] = 0; if ($loud) { echo "after shared ", $n ? 'same' : 'other', "\n"; }
    }
}
released_from_arrays(ROUNDS);
--EXPECT--
{"same":1500,"not same":1500,"equal":0,"less":0,"big":0,"big less":3000,"float":3000,"mixed":0,"mixed equal":3000,"null":3000,"bool":3000,"if":1500,"if not":6000,"nan":0}
[4507507,[5,2999,7],[[1,2],[2999,4]],[9000,0,3000.5],"x-x-x-"]
3000 3000 3000
~null998 after null
~over998 after overwrite same
~unset998 after unset Loud
~one998 ~two998 after two
~null999 after null
~over999 after overwrite same
~unset999 after unset Loud
~one999 ~two999 after two
~null1998 after null
~over1998 after overwrite same
~unset1998 after unset Loud
~one1998 ~two1998 after two
~null1999 after null
~over1999 after overwrite same
~unset1999 after unset Loud
~one1999 ~two1999 after two
~null2998 after null
~over2998 after overwrite same
~unset2998 after unset Loud
~one2998 ~two2998 after two
~null2999 after null
~over2999 after overwrite same
~unset2999 after unset Loud
~one2999 ~two2999 after two
~null998 after null 2
~over998 after overwrite set
~unset998 after unset set1
~one998 ~two998 ~inner998 after pair 2
still there ~shared998 after shared same
~null999 after null 2
~over999 after overwrite set
~unset999 after unset set1
~one999 ~two999 ~inner999 after pair 2
still there ~shared999 after shared same
~null1998 after null 2
~over1998 after overwrite set
~unset1998 after unset set1
~one1998 ~two1998 ~inner1998 after pair 2
still there ~shared1998 after shared same
~null1999 after null 2
~over1999 after overwrite set
~unset1999 after unset set1
~one1999 ~two1999 ~inner1999 after pair 2
still there ~shared1999 after shared same
~null2998 after null 2
~over2998 after overwrite set
~unset2998 after unset set1
~one2998 ~two2998 ~inner2998 after pair 2
still there ~shared2998 after shared same
~null2999 after null 2
~over2999 after overwrite set
~unset2999 after unset set1
~one2999 ~two2999 ~inner2999 after pair 2
still there ~shared2999 after shared same
