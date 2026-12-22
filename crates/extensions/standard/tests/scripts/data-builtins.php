<?php
function inspectArray($a) {
    $pos = key($a);
    $a[] = 'tail';
    var_dump($pos, $a);
}
$ref = 7;
$hole = [1, 2, 3, 4];
unset($hole[1], $hole[3]);
foreach ([
    [], $hole, array_fill(-2, 4, 'x'), [2, &$ref, '7', 7, false, null],
    ['k' => 3, '07' => 7, 9 => 0, 'key' => &$ref],
    [1, '1', '01', '-0', 0, true, '', null, false, '1e0', '+1', "1\0"],
    [PHP_INT_MIN, (string) PHP_INT_MIN, PHP_INT_MAX, (string) PHP_INT_MAX],
] as $a) {
    next($a);
    inspectArray(array_keys($a));
    inspectArray(array_merge($a, $hole));
    inspectArray(array_unique($a));
    inspectArray(array_pad($a, -12, 'x'));
    foreach ([7, '7', 0, '01', '', PHP_INT_MIN] as $n) {
        var_dump(in_array($n, $a, true), array_search($n, $a, true));
    }
    foreach (['array_diff', 'array_intersect', 'array_diff_assoc', 'array_intersect_assoc'] as $name) {
        inspectArray($name($a, ['1', '7', 'x', '', '0']));
    }
    $copy = $a;
    inspectArray(array_splice($copy, -3, 2, ['k' => 9, 8 => 4]));
    inspectArray($copy);
    array_unshift($copy, 'a', 'b');
    inspectArray($copy);
    inspectArray($a);
}
$a = [&$ref, 1, 2];
$b = array_merge($a, $a);
$c = array_splice($a, 0, 1);
$ref = 8;
var_dump($a, $b, $c, array_column([['x' => &$ref], [], (object)['x' => 3]], 'x'));
foreach (['', "a\0b\xff", str_repeat('xyz', 150)."\0abc"] as $s) {
    foreach (['', 'a', 'aa', "\0", "\xff", 'abc', 'xyzx'] as $needle) {
        var_dump(str_contains($s, $needle), strpos($s, $needle));
        if ($needle !== '') {
            var_dump(explode($needle, $s, 3), str_replace($needle, ':', $s));
        }
    }
    foreach (['%s:%04d', '%05s|%20u%%', '%s%3d', '%s:%065d'] as $fmt) {
        var_dump(sprintf($fmt, $s, -42));
    }
}
class TextValue {
    function __toString() {
        echo "string\n";
        return sprintf('%03d', 1);
    }
}
var_dump(array_unique([1, new TextValue, '001']), sprintf('%s:%04d', new TextValue, -1));
foreach ([[1,2,3], [-3,-2,-1], [1,2,1], ['2', 2, '02'], [PHP_INT_MAX,PHP_INT_MIN]] as $keys) {
    $values = array_reverse($keys);
    var_dump(array_flip($keys), array_combine($keys, $values));
}
foreach ([array_fill(-3,4,0), array_fill(1,2,3), array_fill(10,2,4)] as $a) {
    foreach ([array_fill(-4,3,7), array_fill(0,3,1), array_fill(2,1,1)] as $b) {
        inspectArray(array_intersect_key($a,$b));
        inspectArray(array_diff_key($a,$b));
    }
}
foreach (['{"x":"a\\nbé\\u0022","n":1}', '["a","b","\\u0000"]', '"a'."\xff".'bé\\n"'] as $s) {
    foreach ([0, JSON_INVALID_UTF8_SUBSTITUTE, JSON_INVALID_UTF8_IGNORE] as $flags) {
        var_dump(json_decode($s,true,512,$flags), json_last_error());
    }
}

foreach (["a\tb\nc\rd\ve\ff g", "one\0two", "aabbccc"] as $s) {
    var_dump(ucwords($s), ucwords($s, "a..c"), ucwords($s, "A\0"));
}
foreach ([[1, 0, -2, PHP_INT_MIN, PHP_INT_MAX], [3, '02', 2, 'x'], [&$ref, 4]] as $a) {
    var_dump(min($a), max($a));
}
class Tracked {
    function __construct(private int $id) {}
    function __destruct() { echo "drop ", $this->id, "\n"; }
}
$objects = [new Tracked(3), new Tracked(4), new Tracked(5)];
$removed = array_splice($objects, 1, 1, [new Tracked(6)]);
unset($removed);
echo "kept\n";
unset($objects);
set_error_handler(function ($severity, $message) {
    echo $severity, ' ', $message, "\n";
    var_dump(array_unique([1, '1', '01']));
    return true;
});
var_dump(ucwords('test', 'z..a'));
restore_error_handler();

// An unset alias is copied by value except for array_pad.
foreach (['merge','slice','reverse','unshift','splice','unique','column','diff','intersect','combine','pad'] as $op) {
    $z = 17;
    $a = [&$z, 4, 5];
    unset($z);
    $c = $a;
    switch($op) {
        case 'merge': $b = array_merge($a, [3]); break;
        case 'slice': $b = array_slice($a, 0, 2); break;
        case 'reverse': $b = array_reverse($a); break;
        case 'unshift': array_unshift($c, 1); $b = $c; break;
        case 'splice': $b = array_splice($c, 0, 1); break;
        case 'unique': $b = array_unique($a); break;
        case 'column': $b = array_column([$a], 0); break;
        case 'diff': $b = array_diff($a, [4]); break;
        case 'intersect': $b = array_intersect($a, [17]); break;
        case 'combine': $b = array_combine([0,1,2], $a); break;
        case 'pad': $b = array_pad($a, 5, 0); break;
    }
    $b[array_search(17,$b,true)] = 9;
    echo $op,' ', $a[0], "\n";
    unset($b, $a, $c);
}

$packed = [5, 6, 7];
next($packed);
inspectArray(array_merge([], $packed));
inspectArray(array_merge($packed, []));
$shared = 'before';
$rows = [['name' => &$shared, 'id' => 3], [], ['name' => 'ok', 'id' => '03']];
$names = array_column($rows, 'name');
$indexed = array_column($rows, 'name', 'id');
$shared = 'after';
var_dump($names, $indexed, array_column($rows, null, 'id'));
foreach ([PHP_INT_MIN, PHP_INT_MAX - 1, 2147483648, -2147483649] as $base) {
    var_dump(array_combine([$base, $base + 1], ['a', 'b']));
}
