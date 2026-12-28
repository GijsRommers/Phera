--TEST--
Loops by reference that end before the last element
--FILE--
<?php
// A loop by reference makes a reference of the elements it got to, and of no other.
class Loud { function __construct(public $name) {} function __destruct() { echo "drop {$this->name}\n"; } }
class Box {
    public $list = [1, 2, 3];
    static $shared = [1, 2, 3];
    function stop($calls) { foreach ($this->list as $k => &$v) { if ($calls) $this->nothing(); if ($k == 0) break; } unset($v); }
    function nothing() {}
    function fail() { foreach ($this->list as &$v) { $copy = $this->list; throw new Exception; } }
    function leave() { foreach (self::$shared as &$v) { $copy = self::$shared; return $copy; } }
}
/** Which elements an array shares when PHP puts its references in another. */
function tied($name, $make) {
    $a = $make();
    $rows = array_map(null, $a, $a);
    $list = [];
    array_splice($list, 0, 0, $a);
    foreach (array_keys($a) as $key) $a[$key] = 'new';
    echo $name, ' ', json_encode(array_column($rows, 0)), ' ', json_encode($list), "\n";
}
function by_reference(&$a) { foreach ($a as &$v) { nothing(); break; } }
function nothing() {}
function failing(&$a) { foreach ($a as &$v) { $b = $a; throw new Exception; } }

$a = [1, 2]; foreach ($a as &$v) { break; } unset($v);
$b = array_map(null, $a, [0, 0]); $a[1] = 9; echo json_encode($b), "\n";
$a = [1, 2]; foreach ($a as &$v) { break; } unset($v);
$b = []; array_splice($b, 0, 0, $a); $a[1] = 9; echo json_encode($b), "\n";
$a = [new Loud('first'), new Loud('second')]; foreach ($a as &$v) { break; } unset($v);
$b = array_map(null, $a, [0, 0]); $a[1] = 9;
echo "before\n"; $b = null; echo "after\n"; $a = null;

for ($round = 0; $round < 3; $round++) {
    tied('break', function () { $a = [1, 2, 3]; foreach ($a as &$v) { break; } unset($v); return $a; });
    tied('second', function () { $a = [1, 2, 3]; foreach ($a as &$v) { if ($v == 2) break; } unset($v); return $a; });
    tied('all', function () { $a = [1, 2, 3]; foreach ($a as &$v) {} unset($v); return $a; });
    tied('keyed', function () { $a = ['x' => 1, 'y' => 2, 'z' => 3]; foreach ($a as $k => &$v) { if ($k == 'y') break; } unset($v); return $a; });
    tied('copied', function () { $a = [1, 2, 3]; foreach ($a as &$v) { $b = $a; break; } unset($v); return $a; });
    tied('copied, dropped', function () { $a = [1, 2, 3]; foreach ($a as &$v) { $b = $a; $b = null; break; } unset($v); return $a; });
    tied('returned', function () { $a = [1, 2, 3]; $f = function () use (&$a) { foreach ($a as &$v) { $b = $a; return; } }; $f(); return $a; });
    tied('two loops', function () { $a = [1, 2, 3]; foreach ($a as $k => &$v) { $b = $a; foreach ($a as &$w) { $c = $a; break; } if ($k == 1) break; } unset($v, $w); return $a; });
    tied('goto', function () { $a = [1, 2, 3]; foreach ($a as &$v) { $b = $a; goto out; } out: unset($v); return $a; });
    tied('caught', function () { $a = [1, 2, 3]; try { foreach ($a as &$v) { $b = $a; throw new Exception; } } catch (Exception) {} unset($v); return $a; });
    tied('finally', function () { $a = [1, 2, 3]; foreach ($a as &$v) { try { $b = $a; break; } finally { $b = null; } } unset($v); return $a; });
    tied('failing', function () { $a = [1, 2, 3]; try { failing($a); } catch (Exception) {} return $a; });
    tied('parameter', function () { $a = [1, 2, 3]; by_reference($a); return $a; });
    tied('property', function () { $box = new Box; $box->stop(false); return $box->list; });
    tied('property, calls', function () { $box = new Box; $box->stop(true); return $box->list; });
    tied('property, fails', function () { $box = new Box; try { $box->fail(); } catch (Exception) {} return $box->list; });
    tied('static', function () { (new Box)->leave(); $a = Box::$shared; Box::$shared = [1, 2, 3]; return $a; });
    tied('generator', function () { $a = [1, 2, 3]; $g = (function () use (&$a) { foreach ($a as &$v) { yield; } })(); $g->current(); unset($g); return $a; });
    tied('grown', function () { $a = [1, 2, 3]; foreach ($a as $k => &$v) { $b = $a; if ($k == 1) { $a[] = 4; break; } } unset($v); return $a; });
}

// While the loop runs, and the array is copied in it.
$a = [1, 2, 3];
foreach ($a as $k => &$v) {
    $copy ??= $a;
    $rows = array_map(null, $a, [0, 0, 0]);
    $list = [];
    array_splice($list, 0, 0, $a);
    if ($k == 1) break;
}
unset($v);
foreach ([0, 1, 2] as $k) $a[$k] = 'new';
echo json_encode([$copy, $rows, $list]), "\n";

$a = range(1, 200000);
$before = memory_get_usage();
foreach ($a as &$v) { $v = 0; break; }
unset($v);
var_dump(memory_get_usage() - $before < 100000, $a[0], $a[1]);
--EXPECT--
[[1,0],[2,0]]
[1,2]
before
drop second
after
drop first
break ["new",2,3] ["new",2,3]
second ["new","new",3] ["new","new",3]
all ["new","new","new"] ["new","new","new"]
keyed ["new","new",3] ["new","new",3]
copied ["new",2,3] ["new",2,3]
copied, dropped ["new",2,3] ["new",2,3]
returned ["new",2,3] ["new",2,3]
two loops ["new","new",3] ["new","new",3]
goto ["new",2,3] ["new",2,3]
caught ["new",2,3] ["new",2,3]
finally ["new",2,3] ["new",2,3]
failing ["new",2,3] ["new",2,3]
parameter ["new",2,3] ["new",2,3]
property ["new",2,3] ["new",2,3]
property, calls ["new",2,3] ["new",2,3]
property, fails ["new",2,3] ["new",2,3]
static ["new",2,3] ["new",2,3]
generator ["new",2,3] ["new",2,3]
grown [1,"new",3,4] [1,"new",3,4]
break ["new",2,3] ["new",2,3]
second ["new","new",3] ["new","new",3]
all ["new","new","new"] ["new","new","new"]
keyed ["new","new",3] ["new","new",3]
copied ["new",2,3] ["new",2,3]
copied, dropped ["new",2,3] ["new",2,3]
returned ["new",2,3] ["new",2,3]
two loops ["new","new",3] ["new","new",3]
goto ["new",2,3] ["new",2,3]
caught ["new",2,3] ["new",2,3]
finally ["new",2,3] ["new",2,3]
failing ["new",2,3] ["new",2,3]
parameter ["new",2,3] ["new",2,3]
property ["new",2,3] ["new",2,3]
property, calls ["new",2,3] ["new",2,3]
property, fails ["new",2,3] ["new",2,3]
static ["new",2,3] ["new",2,3]
generator ["new",2,3] ["new",2,3]
grown [1,"new",3,4] [1,"new",3,4]
break ["new",2,3] ["new",2,3]
second ["new","new",3] ["new","new",3]
all ["new","new","new"] ["new","new","new"]
keyed ["new","new",3] ["new","new",3]
copied ["new",2,3] ["new",2,3]
copied, dropped ["new",2,3] ["new",2,3]
returned ["new",2,3] ["new",2,3]
two loops ["new","new",3] ["new","new",3]
goto ["new",2,3] ["new",2,3]
caught ["new",2,3] ["new",2,3]
finally ["new",2,3] ["new",2,3]
failing ["new",2,3] ["new",2,3]
parameter ["new",2,3] ["new",2,3]
property ["new",2,3] ["new",2,3]
property, calls ["new",2,3] ["new",2,3]
property, fails ["new",2,3] ["new",2,3]
static ["new",2,3] ["new",2,3]
generator ["new",2,3] ["new",2,3]
grown [1,"new",3,4] [1,"new",3,4]
[["new","new",3],[["new",0],["new",0],[3,0]],["new","new",3]]
bool(true)
int(0)
int(2)
