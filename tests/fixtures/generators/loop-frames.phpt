--TEST--
Generators that call, loop, throw and yield in a foreach
--FILE--
<?php
// Generators that call functions, run other generators and hold loops.
function scale(int $x): int { return $x * 3; }
function numbers(int $n) { for ($i = 0; $i < $n; $i++) yield $i; }
function scaled(iterable $in) { foreach ($in as $k => $v) yield "k$k" => scale($v); }
function odd(iterable $in) { foreach ($in as $k => $v) if ($v & 1) yield $k => $v; }
foreach (odd(scaled(numbers(8))) as $k => $v) echo "$k=$v ";
echo "\n";
foreach (scaled(numbers(3)) as $v) echo "$v ";
echo "\n";
function nested($n) {
    foreach (numbers($n) as $a) {
        foreach ([1, 2] as $b) {
            foreach (scaled(numbers(2)) as $k => $c) yield [$a, $b, $k => $c];
        }
    }
    return "end$n";
}
$g = nested(2);
foreach ($g as $i => $row) echo $i, json_encode($row), ' ';
echo $g->getReturn(), "\n";
// recursion
function tree(array $t, int $d = 0) {
    foreach ($t as $k => $v) {
        if (is_array($v)) { yield $k => $d; foreach (tree($v, $d + 1) as $kk => $vv) yield "$k.$kk" => $vv; }
        else yield $k => "$v@$d";
    }
}
foreach (tree(['a' => 1, 'b' => ['c' => 2, 'd' => ['e' => 3]], 'f' => 4]) as $k => $v) echo "$k:$v ";
echo "\n";
// two consumers in turns
$a = scaled(numbers(4)); $b = scaled(numbers(4));
foreach ($a as $k => $v) { echo $k, $v, '/', $b->key(), $b->current(), ' '; $b->next(); }
echo "\n";
// break out and go on by hand
$g = scaled(numbers(6));
foreach ($g as $k => $v) { if ($v >= 6) break; }
echo $g->key(), ' '; $g->next(); echo $g->current(), "\n";
try { foreach ($g as $v) echo $v; } catch (Exception $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
// keys and values that are variables, references and arrays
function refs() { $x = 1; $r = &$x; while ($x < 4) { yield $r => $x; $r++; } }
foreach (refs() as $k => $v) echo "$k>$v ";
echo "\n";
function arrays() { $a = []; for ($i = 0; $i < 3; $i++) { $a[] = $i; yield $a; } }
foreach (arrays() as $a) { $a[] = 'x'; echo json_encode($a); }
echo "\n";
// the loop variable is an element or a property
$o = new stdClass; $arr = [];
foreach (numbers(3) as $arr[] ) {}
foreach (numbers(3) as $o->p) echo $o->p;
echo json_encode($arr), "\n";
foreach (scaled(numbers(2)) as $k => [$q]) var_dump($q);
function pairs() { yield [1, [2, 3]]; yield [4, [5, 6]]; }
foreach (pairs() as [$x, [$y, $z]]) echo $x + $y + $z, ' ';
echo "\n";
// static, $this, closures, arrow
class LoopFrames {
    private array $items = ['p' => 1, 'q' => 2];
    static int $made = 0;
    function each() { foreach ($this->items as $k => $v) yield $k => $this->twice($v); }
    private function twice($v) { static::$made++; return $v * 2; }
    static function make() { yield from (new static)->each(); return static::class; }
}
$g = LoopFrames::make();
foreach ($g as $k => $v) echo "$k$v ";
echo $g->getReturn(), LoopFrames::$made, "\n";
$add = 10;
$c = function ($n) use (&$add) { while ($n--) { $add++; yield $add => fn() => $n; } };
foreach ($c(3) as $k => $f) echo $k, $f(), ' ';
echo $add, "\n";
function counter() { static $n = 0; yield ++$n; yield ++$n; }
foreach (counter() as $v) echo $v; foreach (counter() as $v) echo $v; echo "\n";
function none() { return 5; yield; }
foreach (none() as $v) echo 'never'; $g = none(); foreach ($g as $v); echo $g->getReturn(), "\n";
function args(...$a) { yield func_get_args(); yield $a; yield func_num_args(); }
foreach (args(1, 'b', [3]) as $v) echo json_encode($v); echo "\n";
function vars() { $v = 'dyn'; $$v = 7; yield compact('dyn'); extract(['ex' => 8]); yield $ex; yield array_keys(get_defined_vars()); }
foreach (vars() as $v) echo json_encode($v); echo "\n";
$v = 0; $r = &$v; foreach (numbers(3) as $v) echo $r; echo "\n"; unset($r);
function globals() { yield 1; global $w, $wk; $w = 5; yield 'k' => 2; $q = &$w; yield 3; }
foreach (globals() as $wk => $w) echo $wk, $w, ' '; echo $w, "\n";
class TypedLoop { public int $i = 0; } $o = new TypedLoop; $ti = &$o->i; try { foreach (pairs() as $ti); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
foreach (pairs() as $same => $same) echo json_encode($same), ' '; foreach (new ArrayIterator(['q' => 1]) as $same => $same) echo $same, "\n";
function late() { yield 'a' => 1; global $ti2, $o; $ti2 = 5; $GLOBALS['holder'] = $o; yield 'b' => 2; yield 'c' => []; }
$o->i = 0; foreach (late() as $lk => $ti2) { if ($lk === 'a') { unset($ti2); } elseif ($lk === 'b') { $o->i = 9; $ti2 = &$o->i; } echo $lk, json_encode($o), ' '; }
--EXPECTF--
k1=3 k3=9 k5=15 k7=21 
0 3 6 
0{"0":0,"1":1,"k0":0} 1{"0":0,"1":1,"k1":3} 2{"0":0,"1":2,"k0":0} 3{"0":0,"1":2,"k1":3} 4{"0":1,"1":1,"k0":0} 5{"0":1,"1":1,"k1":3} 6{"0":1,"1":2,"k0":0} 7{"0":1,"1":2,"k1":3} end2
a:1@0 b:0 b.c:2@1 b.d:1 b.d.e:3@2 f:4@0 
k00/k00 k13/k13 k26/k26 k39/k39 
k2 9
Exception: Cannot rewind a generator that was already run
1>1 2>2 3>3 
[0,"x"][0,1,"x"][0,1,2,"x"]
012[0,1,2]

Warning: Cannot use int as array in %s on line 52
NULL

Warning: Cannot use int as array in %s on line 52
NULL
6 15 
p2 q4 LoopFrames2
112 121 130 13
1234
5
[1,"b",[3]][1,"b",[3]]3
{"dyn":7}8["v","ex","dyn"]
012
01 k2 13 3
Cannot assign array to reference held by property TypedLoop::$i of type int
0 1 q
a{"i":0} b{"i":9} 
Fatal error: Uncaught TypeError: Cannot assign array to reference held by property TypedLoop::$i of type int in %s:85
Stack trace:
#0 {main}
  thrown in %s on line 85
