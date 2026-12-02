--TEST--
WeakMap reads, writes, isset, unset, errors, references, iteration with removals, compaction and lifetimes match PHP
--FILE--
<?php
class D { function __construct(public string $name) {} function __destruct() { echo "free {$this->name}\n"; } }
// Object ids are left out: how PHP numbers closures and temporaries is not the subject here.
function show(WeakMap $map) { $out = []; foreach ($map as $k => $v) { $out[] = get_class($k) . '=' . (is_object($v) ? get_class($v) : var_export($v, true)); } echo count($map), ' [', implode(' ', $out), "]\n"; }
function run(callable $case) { try { $case(); } catch (Throwable $e) { echo get_class($e), ': ', preg_replace('/#\d+/', '#N', $e->getMessage()), "\n"; } }

// Register base: read, write, isset, ??, empty, unset, in a function and in a loop.
function registers() {
    $map = new WeakMap; $a = new stdClass; $b = new stdClass;
    $map[$a] = 1; $map[$b] = null;
    var_dump($map[$a], isset($map[$a]), isset($map[$b]), $map[$b] ?? 'dflt', empty($map[$a]), empty($map[$b]));
    var_dump(array_key_exists(0, [$map[$b]]));
    $c = new stdClass;
    var_dump(isset($map[$c]), $map[$c] ?? 'missing', empty($map[$c]));
    unset($map[$c]); unset($map[$a]);
    var_dump(isset($map[$a]), count($map));
    for ($i = 0; $i < 5; $i++) { $map[$a] = $i; $map[$a] += 10; }
    var_dump($map[$a]);
    $map[$a] .= 'x'; $map[$a]++;
    var_dump($map[$a]);
    show($map);
}
registers();

// Errors.
$map = new WeakMap; $o = new stdClass;
run(fn() => $map[$o]);
run(function () use ($map) { $map[] = 1; });
run(function () use ($map) { $map['k'] = 1; });
run(fn() => $map[1]);
run(fn() => var_dump(isset($map['x'])));
run(function () use ($map) { unset($map[1.5]); });
run(fn() => var_dump($map['x'] ?? 'dflt'));
run(function () use ($map, $o) { $x = $map[$o]; });
run(function () use ($map) { $map->foo = 1; });
run(function () use ($map, $o) { $map[$o][] = 1; var_dump($map[$o]); });

// References.
$map = new WeakMap; $o = new stdClass; $n = 1;
$map[$o] = 5;
$r = &$map[$o]; $r = 6; var_dump($map[$o]);
$map[$o] = &$n; $n = 7; var_dump($map[$o]);
unset($r, $n);
foreach ($map as $k => &$v) { $v = 'by ref'; } unset($v);
var_dump($map[$o]);
$map[$o] = []; $map[$o]['x'] = 1; $map[$o]['y'][] = 2; var_dump($map[$o]);

// Lifetimes and destructor order.
$map = new WeakMap; $k1 = new stdClass; $k2 = new stdClass; $k3 = new stdClass;
$map[$k1] = new D('v1'); $map[$k2] = new D('v2'); $map[$k3] = new D('v3');
echo "overwrite\n"; $map[$k1] = new D('v1b');
echo "unset\n"; unset($map[$k2]);
echo "drop key\n"; unset($k3);
show($map);
echo "drop map\n"; unset($map);
echo "after\n";

// Iteration with changes.
$map = new WeakMap; $keys = [];
for ($i = 0; $i < 6; $i++) { $keys[$i] = new stdClass; $map[$keys[$i]] = $i; }
foreach ($map as $k => $v) { echo $v, ' '; if ($v % 2 == 0) unset($map[$k]); } echo "\n";
show($map);
foreach ($map as $k => $v) { echo $v, ' '; if ($v == 1) { $extra = new stdClass; $map[$extra] = 'new'; } } echo "\n";
show($map);
unset($keys[3]);
foreach ($map as $v) { echo var_export($v, true), ' '; } echo "\n";

// Removals during a loop: of the current entry, of later and earlier ones, two in a row, by a key's death.
function loop(string $label, callable $body) {
    $map = new WeakMap; $keys = [];
    for ($i = 0; $i < 8; $i++) { $keys[$i] = new stdClass; $map[$keys[$i]] = $i; }
    echo $label, ':';
    foreach ($map as $k => $v) { echo ' ', $v; $body($map, $keys, $v, $k); }
    $rest = []; foreach ($map as $v) { $rest[] = $v; } echo ' | ', implode(',', $rest), "\n";
}
loop('current', function ($map, &$keys, $v, $k) { if ($v == 2) unset($map[$k]); });
loop('next', function ($map, &$keys, $v, $k) { if ($v == 2) unset($map[$keys[3]]); });
loop('earlier', function ($map, &$keys, $v, $k) { if ($v == 4) unset($map[$keys[1]]); });
loop('two', function ($map, &$keys, $v, $k) { if ($v == 2) { unset($map[$k]); unset($map[$keys[3]]); } });
loop('death', function ($map, &$keys, $v, $k) { if ($v == 5) unset($keys[5]); });
loop('death ahead', function ($map, &$keys, $v, $k) { if ($v == 1) unset($keys[2]); });
loop('readd', function ($map, &$keys, $v, $k) { if ($v == 3) { unset($map[$k]); $map[$k] = 'again'; } });
loop('last', function ($map, &$keys, $v, $k) { if ($v == 7) unset($map[$k]); });

// Many insertions and removals: the order survives compaction.
$map = new WeakMap; $keys = [];
for ($i = 0; $i < 200; $i++) { $keys[$i] = new stdClass; $map[$keys[$i]] = $i; }
for ($i = 0; $i < 200; $i++) { if ($i % 3) unset($map[$keys[$i]]); }
for ($i = 0; $i < 150; $i++) { if ($i % 5 == 0) unset($keys[$i]); }
for ($i = 200; $i < 260; $i++) { $keys[$i] = new stdClass; $map[$keys[$i]] = $i; }
$map[$keys[1]] = 'back';
$seen = []; foreach ($map as $k => $v) { $seen[] = $v; }
echo count($map), ': ', implode(',', $seen), "\n";
$i = 0; foreach ($map as $k => $v) { if ($i++ < 3) { unset($map[$k]); $nk = new stdClass; $keys[] = $nk; $map[$nk] = "n$i"; } }
$seen = []; foreach ($map as $k => $v) { $seen[] = $v; } echo count($map), ': ', implode(',', $seen), "\n";

// Clone, var_dump, comparison, two maps sharing keys.
$m1 = new WeakMap; $m2 = new WeakMap; $a = new stdClass; $b = new stdClass;
$m1[$a] = 'a1'; $m1[$b] = 'b1'; $m2[$b] = 'b2'; $m2[$a] = 'a2';
$m3 = clone $m1; $m3[$a] = 'a3'; unset($m3[$b]);
var_dump($m1[$a], $m2[$a], $m3[$a], isset($m3[$b]), count($m1), count($m2), count($m3));
print_r($m2); echo "\n";
unset($m1); var_dump(count($m2), $m2[$b]);

// A key's id reused by a new object is not the old key.
$map = new WeakMap; $x = new stdClass; $id = spl_object_id($x); $map[$x] = 'old'; unset($x);
$y = new stdClass; var_dump(spl_object_id($y) === $id, isset($map[$y]), count($map));
$map[$y] = 'new'; show($map);

// Property base (Laravel's Once).
class Once {
    public WeakMap $values;
    function __construct() { $this->values = new WeakMap; }
    function value(object $object, string $hash, callable $make) {
        if (! isset($this->values[$object])) { $this->values[$object] = []; }
        if (array_key_exists($hash, $this->values[$object])) { return $this->values[$object][$hash]; }
        return $this->values[$object][$hash] = $make();
    }
}
$once = new Once; $o1 = new stdClass; $o2 = new stdClass; $calls = 0;
for ($i = 0; $i < 5; $i++) { $once->value($o1, 'h', function () use (&$calls) { return ++$calls; }); $once->value($o2, 'h', function () use (&$calls) { return ++$calls; }); }
var_dump($calls, $once->value($o1, 'h', fn() => 0), $once->value($o2, 'h', fn() => 0), count($once->values));
unset($o1); var_dump(count($once->values));

// Cycles through the map.
$map = new WeakMap; $k = new stdClass; $map[$k] = $k; unset($k); var_dump(gc_collect_cycles() >= 0, count($map));
$map = new WeakMap; $k = new stdClass; $k->map = $map; $map[$k] = [$map]; unset($map, $k); var_dump(gc_collect_cycles());
echo "done\n";
--EXPECTF--
int(1)
bool(true)
bool(false)
string(4) "dflt"
bool(false)
bool(true)
bool(true)
bool(false)
string(7) "missing"
bool(true)
bool(false)
int(1)
int(14)

Deprecated: Increment on non-numeric string is deprecated, use str_increment() instead in %s on line 19
string(3) "14y"
2 [stdClass=NULL stdClass='14y']
Error: Object stdClass#N not contained in WeakMap
Error: Cannot append to WeakMap
TypeError: WeakMap key must be an object
TypeError: WeakMap key must be an object
TypeError: WeakMap key must be an object
TypeError: WeakMap key must be an object
TypeError: WeakMap key must be an object
Error: Object stdClass#N not contained in WeakMap
Error: Cannot create dynamic property WeakMap::$foo
Error: Object stdClass#N not contained in WeakMap
int(6)
int(7)
string(6) "by ref"
array(2) {
  ["x"]=>
  int(1)
  ["y"]=>
  array(1) {
    [0]=>
    int(2)
  }
}
overwrite
free v1
unset
free v2
drop key
free v3
1 [stdClass=D]
drop map
free v1b
after
0 2 4 
3 [stdClass=1 stdClass=3 stdClass=5]
1 3 5 new 
4 [stdClass=1 stdClass=3 stdClass=5 stdClass='new']
1 5 'new' 
current: 0 1 2 4 5 6 7 | 0,1,3,4,5,6,7
next: 0 1 2 4 5 6 7 | 0,1,2,4,5,6,7
earlier: 0 1 2 3 4 5 6 7 | 0,2,3,4,5,6,7
two: 0 1 2 5 6 7 | 0,1,4,5,6,7
death: 0 1 2 3 4 5 6 7 | 0,1,2,3,4,6,7
death ahead: 0 1 3 4 5 6 7 | 0,1,3,4,5,6,7
readd: 0 1 2 3 5 6 7 again | 0,1,2,4,5,6,7,again
last: 0 1 2 3 4 5 6 7 | 0,1,2,3,4,5,6
118: 3,6,9,12,18,21,24,27,33,36,39,42,48,51,54,57,63,66,69,72,78,81,84,87,93,96,99,102,108,111,114,117,123,126,129,132,138,141,144,147,150,153,156,159,162,165,168,171,174,177,180,183,186,189,192,195,198,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,back
118: 6,12,21,24,27,33,36,39,42,48,51,54,57,63,66,69,72,78,81,84,87,93,96,99,102,108,111,114,117,123,126,129,132,138,141,144,147,150,153,156,159,162,165,168,171,174,177,180,183,186,189,192,195,198,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255,256,257,258,259,back,n1,n2,n3
string(2) "a1"
string(2) "a2"
string(2) "a3"
bool(false)
int(2)
int(2)
int(1)
WeakMap Object
(
    [0] => Array
        (
            [key] => stdClass Object
                (
                )

            [value] => b2
        )

    [1] => Array
        (
            [key] => stdClass Object
                (
                )

            [value] => a2
        )

)

int(2)
string(2) "b2"
bool(true)
bool(false)
int(0)
1 [stdClass='new']
int(2)
int(1)
int(2)
int(2)
int(1)
bool(true)
int(0)
int(0)
done
