--TEST--
Loops that change what they walk, and what they walk with
--FILE--
<?php
ob_start(fn($out) => str_replace(__FILE__, 'test.php', $out));
class D { function __construct(public $n) {} function __destruct() { echo "~{$this->n} "; } }
class O { public $a = [1, 2, 3]; public $k; public $v; protected $h = 1; private $s = 2; public $list = ['x' => 1, 'y' => 2]; function own() { foreach ($this as $k => $v) echo $k, '=', json_encode($v), ' '; echo "\n"; } function walk() { foreach ($this->list as $k => &$v) { $v = "$k$v"; } unset($v); return $this->list; } }
function t1($a) { foreach ($a as $k => $v) { if ($k === 1) { $a[] = 'new'; unset($a[2]); } echo "$k=>$v "; } echo count($a), "\n"; }
function t2($a) { foreach ($a as $k => &$v) { if ($v === 1) { $a[] = 'new'; } if ($v === 2) unset($a[3]); $v .= '!'; echo "$k=>$v "; } unset($v); echo json_encode($a), "\n"; }
function t3($a) { foreach ($a as $a) echo json_encode($a), ' '; echo "\n"; }
function t4($a) { foreach ($a as $k => $a[$k]) {} foreach ($a as $b[]) {} echo json_encode([$a, $b]), "\n"; }
function t5($a) { foreach ($a as $x) foreach ($a as $y) { if ($y == 2) continue 2; if ($x == 3) break 2; echo "$x$y "; } echo "\n"; }
function t6($o) { foreach ($o->a as $o->k => $o->v) echo $o->k, $o->v, ' '; foreach ($o as $k => $v) echo $k, ' '; echo "\n"; $o->own(); echo json_encode($o->walk()), "\n"; }
function t7($a) { $r = &$a; foreach ($a as $k => $v) { $r[$k] = $v * 2; if ($k == 0) $r[] = 99; echo $v, ' '; } echo json_encode($a), "\n"; }
function t8() { foreach ([new D(1), new D(2)] as $d) echo $d->n, ' '; echo "end\n"; unset($d); echo "\n"; }
function t9($a) { try { foreach ($a as $v) { if ($v == 2) throw new Exception("at $v"); echo $v; } } catch (Exception $e) { echo $e->getMessage(), "\n"; } foreach ($a as $v) { if ($v == 2) return $v; } }
function t10($a) { foreach ($a as $v) {} var_dump(isset($v)); foreach ([] as $q) {} var_dump(isset($q)); foreach ($a as $k => $v) {} echo $k ?? 'none', "\n"; }
function gen($a) { foreach ($a as $k => $v) { $x = yield $k => $v; if ($x) $a[] = $x; } }
function t11($a) { foreach (gen($a) as $k => $v) echo "$k=>$v "; $g = gen($a); foreach ($g as $v) { echo $v; } echo "\n"; }
function t12($a) { foreach ($a as &$v) $v++; echo json_encode($a); foreach ($a as $v) {} echo json_encode($a), "\n"; }
function t13(&$a) { foreach ($a as $k => $v) { unset($a[$k]); echo "$k "; } echo count($a), "\n"; }
function t14($a) { foreach ($a as $k => &$v) { unset($a[$k]); echo "$k "; } unset($v); echo count($a), "\n"; }
function t15() { static $s = [1, 2]; foreach ($s as $v) { $s[] = $v; } return count($s); }
function t16($a) { foreach ($a as ['n' => $n, 'l' => [$x, $y]]) echo $n, $x, $y, ' '; foreach ($a as $i => ['n' => &$z]) $z = $i; unset($z); echo json_encode($a), "\n"; }
function t17($x) { foreach ($x as $k => $v) echo $k; echo "done\n"; }
function t18($a) { $i = 0; foreach ($a as $k => $v) { $i++; $b = $a; $b[$k] = 0; $a = $b; } return [$i, $a]; }
function t19($a) { foreach ($a as $k => $v) { $f = function () use ($v, &$a, $k) { $a[$k] = $v . 'c'; }; $f(); } return $a; }
function t20() { $a = ['a' => 1, 'b' => 2, 'c' => 3]; unset($a['a']); foreach ($a as $k => $v) { echo $k, $v; } $l = [1, 2, 3, 4]; unset($l[0], $l[2]); foreach ($l as $k => $v) echo $k, $v, ' '; foreach ($l as $k => &$r) { $r = $k; } unset($r); echo json_encode($l), "\n"; }
function t21() { $a = [1, 2, 3]; foreach ($a as $k => $v) { $$k = 1; $n = 'v'; $$n = 'dyn'; echo $v; } extract(['k' => 'ex']); echo $k, "\n"; }
function t22() { $a = [3, 1, 2]; foreach ($a as $v) { sort($a); echo $v; } foreach ($a as &$v) { if ($v == 1) array_push($a, 7); echo $v; } unset($v); echo json_encode($a), "\n"; }
function t23() { $x = [[1, 2], [3, 4]]; foreach ($x as $row) foreach ($row as $c) echo $c; foreach ($x as &$row) foreach ($row as &$c) $c *= 2; unset($row, $c); echo json_encode($x), "\n"; }
function t24() { $a = ['x' => new D('x'), 'y' => new D('y')]; foreach ($a as $k => $v) { unset($a[$k]); echo "un$k "; unset($v); echo "loop "; } echo "after\n"; }
function t25() { $a = [1, 2, 3]; foreach ($a as $k => $v) { if ($k == 0) { $a = null; } echo $v; } var_dump($a); $b = [1, 2]; foreach ($b as &$v) { $b = 'str'; echo $v; } var_dump($b); }
for ($i = 0; $i < 3; $i++) {
    t1([1, 2, 3]); t1(['a' => 1, 1 => 2, 2 => 3]); t2([1, 2, 3, 4]); t2(['q' => 1, 'w' => 2, 3 => 4]); t3([[1], 2, 'x']); t4([5, 6]); t5([1, 2, 3]); t6(new O); t7([1, 2, 3]); t8(); t9([1, 2, 3]); t10([null]); t10(['z' => 0]); t11([1, 2]); t11(['a' => 1]);
    t12([1, 2, 3]); $z = [1, 'b' => 2, 3]; t13($z); t14([1, 2, 'c' => 3]); echo t15(), "\n"; t16([['n' => 1, 'l' => [2, 3]], ['n' => 4, 'l' => [5, 6]]]); echo json_encode([t18([1, 2, 3]), t19(['x' => 1, 2])]), "\n"; t20(); t21(); t22(); t23(); t24(); t25();
    foreach ([null, 5, 'str', false] as $bad) t17($bad); t17(new ArrayIterator([1, 2])); t17(new ArrayObject(['p' => 1])); t17([]);
}
class It implements Iterator { private $i = 0; function __construct(private $n) {} function current(): mixed { echo "c"; return $this->i; } function key(): mixed { echo "k"; return "k{$this->i}"; } function next(): void { echo "n"; $this->i++; } function rewind(): void { echo "r"; $this->i = 0; } function valid(): bool { echo "v"; return $this->i < $this->n; } }
class Agg implements IteratorAggregate { function getIterator(): Iterator { return new It(2); } }
foreach (new It(2) as $k => $v) echo "[$k$v]"; foreach (new It(2) as $v) echo "[$v]"; foreach (new Agg as $v) echo "[$v]"; echo "\n";
set_error_handler(function ($n, $m) { global $arr; echo "<$m>"; $arr = ['handler']; return true; });
$arr = [1, 2]; foreach ($arr as $k => $v) { echo $undef; echo $v; } var_dump($arr);
foreach ($nothing as $v) {} foreach ($arr['zz'] as $v) {} echo "\n";
function big() { $a = range(0, 999); $s = 0; foreach ($a as $k => $v) $s += $k * $v; foreach ($a as $v) $s += $v; $m = []; foreach ($a as $k => $v) $m["k$k"] = $v; foreach ($m as $k => $v) $s += strlen($k) + $v; foreach ($m as $k => &$v) $v = $v + 1; unset($v); $t = []; foreach ($m as $k => $v) $t[$k] = ($t[$k] ?? 0) + $v; foreach ($m as $k => $v) $t[$k] += $v; return [$s, array_sum($t)]; }
var_dump(big());
function deep($n, $a) { foreach ($a as $v) { if ($n > 0) $r[] = deep($n - 1, $a); else return $v; } return count($r); } var_dump(deep(4, [1, 2, 3]));
--EXPECT--
0=>1 1=>2 2=>3 3
a=>1 1=>2 2=>3 3
0=>1! 1=>2! 2=>3! 4=>new! {"0":"1!","1":"2!","2":"3!","4":"new!"}
q=>1! w=>2! 4=>new! {"q":"1!","w":"2!","4":"new!"}
[1] 2 "x" 

Warning: Undefined variable $k in test.php on line 8

Deprecated: Using null as an array offset is deprecated, use an empty string instead in test.php on line 8
[{"0":6,"1":6,"":5},[6,6,5]]
11 21 
01 12 23 a k v list 
a=[1,2,3] k=2 v=3 h=1 s=2 list={"x":1,"y":2} 
{"x":"x1","y":"y2"}
1 2 3 [2,4,6,99]
1 2 ~1 end
~2 
1at 2
bool(false)
bool(false)
0
bool(true)
bool(false)
z
0=>1 1=>2 12
a=>1 1
[2,3,4][2,3,3]
0 b 1 0
0 1 c 0
4
123 456 [{"n":0,"l":[2,3]},{"n":1,"l":[5,6]}]
[[3,[0,0,0]],{"x":"1c","0":"2c"}]
b2c312 34 {"1":1,"3":3}
dyndyndynex
3121237[1,2,3,7]
1234[[2,4],[6,8]]
unx loop uny loop ~x ~y after
123NULL
1
Warning: foreach() argument must be of type array|object, string given in test.php on line 30
string(3) "str"

Warning: foreach() argument must be of type array|object, null given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, int given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, string given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, false given in test.php on line 22
done
01done
pdone
done
0=>1 1=>2 2=>3 3
a=>1 1=>2 2=>3 3
0=>1! 1=>2! 2=>3! 4=>new! {"0":"1!","1":"2!","2":"3!","4":"new!"}
q=>1! w=>2! 4=>new! {"q":"1!","w":"2!","4":"new!"}
[1] 2 "x" 

Warning: Undefined variable $k in test.php on line 8

Deprecated: Using null as an array offset is deprecated, use an empty string instead in test.php on line 8
[{"0":6,"1":6,"":5},[6,6,5]]
11 21 
01 12 23 a k v list 
a=[1,2,3] k=2 v=3 h=1 s=2 list={"x":1,"y":2} 
{"x":"x1","y":"y2"}
1 2 3 [2,4,6,99]
1 2 ~1 end
~2 
1at 2
bool(false)
bool(false)
0
bool(true)
bool(false)
z
0=>1 1=>2 12
a=>1 1
[2,3,4][2,3,3]
0 b 1 0
0 1 c 0
8
123 456 [{"n":0,"l":[2,3]},{"n":1,"l":[5,6]}]
[[3,[0,0,0]],{"x":"1c","0":"2c"}]
b2c312 34 {"1":1,"3":3}
dyndyndynex
3121237[1,2,3,7]
1234[[2,4],[6,8]]
unx loop uny loop ~x ~y after
123NULL
1
Warning: foreach() argument must be of type array|object, string given in test.php on line 30
string(3) "str"

Warning: foreach() argument must be of type array|object, null given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, int given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, string given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, false given in test.php on line 22
done
01done
pdone
done
0=>1 1=>2 2=>3 3
a=>1 1=>2 2=>3 3
0=>1! 1=>2! 2=>3! 4=>new! {"0":"1!","1":"2!","2":"3!","4":"new!"}
q=>1! w=>2! 4=>new! {"q":"1!","w":"2!","4":"new!"}
[1] 2 "x" 

Warning: Undefined variable $k in test.php on line 8

Deprecated: Using null as an array offset is deprecated, use an empty string instead in test.php on line 8
[{"0":6,"1":6,"":5},[6,6,5]]
11 21 
01 12 23 a k v list 
a=[1,2,3] k=2 v=3 h=1 s=2 list={"x":1,"y":2} 
{"x":"x1","y":"y2"}
1 2 3 [2,4,6,99]
1 2 ~1 end
~2 
1at 2
bool(false)
bool(false)
0
bool(true)
bool(false)
z
0=>1 1=>2 12
a=>1 1
[2,3,4][2,3,3]
0 b 1 0
0 1 c 0
16
123 456 [{"n":0,"l":[2,3]},{"n":1,"l":[5,6]}]
[[3,[0,0,0]],{"x":"1c","0":"2c"}]
b2c312 34 {"1":1,"3":3}
dyndyndynex
3121237[1,2,3,7]
1234[[2,4],[6,8]]
unx loop uny loop ~x ~y after
123NULL
1
Warning: foreach() argument must be of type array|object, string given in test.php on line 30
string(3) "str"

Warning: foreach() argument must be of type array|object, null given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, int given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, string given in test.php on line 22
done

Warning: foreach() argument must be of type array|object, false given in test.php on line 22
done
01done
pdone
done
rvck[k00]nvck[k11]nvrvc[0]nvc[1]nvrvc[0]nvc[1]nv
<Undefined variable $undef>1<Undefined variable $undef>2array(1) {
  [0]=>
  string(7) "handler"
}
<Undefined variable $nothing><foreach() argument must be of type array|object, null given><Undefined array key "zz"><foreach() argument must be of type array|object, null given>
array(2) {
  [0]=>
  int(333836390)
  [1]=>
  int(1001000)
}
int(3)
