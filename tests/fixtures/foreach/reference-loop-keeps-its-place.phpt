--TEST--
A foreach by reference keeps its place when the array moves its elements
--FILE--
<?php
// Every case prints the keys and values a by-reference loop visits.
function show($n, $seen, $a) { echo $n, ': ', implode(' ', $seen), ' | ', json_encode($a), "\n"; }
function run($n, $a, $body, $max = 40) {
    $seen = []; $i = 0;
    foreach ($a as $k => &$v) { $seen[] = "$k=" . (is_array($v) ? 'arr' : $v); if (++$i >= $max) { $seen[] = 'max'; break; } $body($a, $k, $v, $i); }
    unset($v); show($n, $seen, $a);
}
function m($n) { $a = []; for ($i = 0; $i < $n; $i++) $a["k$i"] = $i; return $a; }
foreach (['list' => fn($n) => range(0, $n - 1), 'map' => 'm'] as $kind => $make) {
    foreach ([[10,6],[10,3],[40,25]] as [$n, $m]) {
        run("$kind holes $n $m", $make($n), function (&$a, $k, $v, $i) use ($m) { if ($i <= $m) unset($a[$k]); if ($i == $m) $a[] = 'x'; }, 200);
        run("$kind holes ahead $n $m", $make($n), function (&$a, $k, $v, $i) use ($m) { if ($i == 2) { $j = 0; foreach ($a as $kk => $_) { if ($j++ < $m) unset($a[$kk]); } $a[] = 'x'; $a[] = 'y'; } }, 200);
    }
    for ($at = 1; $at <= 5; $at++) {
        run("$kind shift at $at", $make(5), function (&$a, $k, $v, $i) use ($at) { if ($i == $at) array_shift($a); });
        run("$kind shift+append at $at", $make(5), function (&$a, $k, $v, $i) use ($at) { if ($i == $at) { array_shift($a); $a[] = 'n'; $a[] = 'o'; } });
        run("$kind unshift at $at", $make(5), function (&$a, $k, $v, $i) use ($at) { if ($i == $at) array_unshift($a, 'p', 'q'); });
        run("$kind pop at $at", $make(5), function (&$a, $k, $v, $i) use ($at) { if ($i == $at) { array_pop($a); $a[] = 'n'; } });
        run("$kind sort at $at", $make(5), function (&$a, $k, $v, $i) use ($at) { if ($i == $at) rsort($a); });
        run("$kind asort at $at", $make(5), function (&$a, $k, $v, $i) use ($at) { if ($i == $at) arsort($a); });
        run("$kind assign at $at", $make(5), function (&$a, $k, $v, $i) use ($at) { if ($i == $at) $a = ['s', 't', 'u']; });
        ob_start();
        for ($off = 0; $off <= 5; $off++) for ($len = 0; $len <= 5 - $off; $len++) for ($r = 0; $r <= 2; $r++)
            run("$kind splice at $at $off $len $r", $make(5), function (&$a, $k, $v, $i) use ($at, $off, $len, $r) { if ($i == $at) array_splice($a, $off, $len, array_fill(0, $r, 'r')); });
        echo "$kind splices at $at: ", md5(ob_get_clean()), "\n";
    }
    run("$kind mixed keys shift", [3 => 'a', 'x' => 'b', 9 => 'c', 'y' => 'd'], function (&$a, $k, $v, $i) { if ($i == 2) array_shift($a); if ($i == 3) $a[] = 'n'; });
    run("$kind copy goes on", $make(5), function (&$a, $k, $v, $i) { if ($i == 2) { $b = $a; $b['z'] = 'z'; $a = $b; } });
    run("$kind copy with holes goes on", $make(12), function (&$a, $k, $v, $i) use ($kind) { if ($i == 8) { $b = $a; $j = 0; foreach ($a as $kk => $_) if ($j++ < 7) unset($b[$kk]); $b['z'] = 'z'; $a = $b; } }, 60);
    run("$kind own holes after a copy", $make(12), function (&$a, $k, $v, $i) use (&$keep) { if ($i == 8) { $keep = $a; $j = 0; foreach ($keep as $kk => $_) if ($j++ < 7) unset($a[$kk]); $a['z'] = 'z'; } }, 60);
    run("$kind back again", $make(5), function (&$a, $k, $v, $i) { if ($i == 3) { $b = $a; $a = [1]; $a = $b; } });
    run("$kind other with pointer", $make(5), function (&$a, $k, $v, $i) { if ($i == 1) { $b = ['q', 'r', 's']; next($b); $a = $b; } });
}
// The same loops inside one frame: the subject is a variable of the frame.
$a = [1, 2, 3, 4, 5]; $s = []; $i = 0;
foreach ($a as $k => &$v) { $s[] = $v; if (++$i == 2) { $b = $a; $b[] = 6; $a = $b; } if ($i > 20) break; } unset($v); show('frame copy', $s, $a);
$a = [1, 2, 3, 4, 5]; $s = []; $i = 0;
foreach ($a as $k => &$v) { $s[] = $v; if (++$i == 2) { $b = [7, 8, 9]; next($b); $a = $b; } if ($i > 20) break; } unset($v); show('frame other', $s, $a);
$a = [1, 2, 3, 4, 5]; $s = []; $i = 0;
foreach ($a as $k => &$v) { $s[] = $v; if (++$i == 3) { $b = $a; $a = [1]; $a = $b; } if ($i > 20) break; } unset($v); show('frame back', $s, $a);
$a = [1, 2, 3, 4, 5]; $s = []; $i = 0;
foreach ($a as $k => &$v) { $s[] = $v; if (++$i == 2) { $a = array_values($a); } if ($i > 20) break; } unset($v); show('frame values', $s, $a);
$a = [1, 2, 3, 4, 5]; $s = []; $i = 0;
foreach ($a as $k => &$v) { $s[] = $v; if (++$i == 2) { $a = array_merge($a, [6]); } if ($i > 20) break; } unset($v); show('frame merge', $s, $a);
// Nested loops over one array, holes closed in the inner one.
$a = range(0, 11); $s = [];
foreach ($a as $k => &$v) { $s[] = "o$k"; foreach ($a as $kk => &$vv) { $s[] = $kk; if (count($a) > 4 && $kk < 9) { unset($a[$kk]); if (count($a) == 4) { $a[] = 'x'; $a[] = 'y'; } } } unset($vv); if (count($s) > 200) break; } unset($v);
show('nested', $s, $a);
// More loops than a byte can count.
function deep(&$a, $d) { global $total; foreach ($a as $k => &$v) { $total++; if ($d) deep($a, $d - 1); else { foreach (array_keys($a) as $j => $kk) if ($j < 9) unset($a[$kk]); $a[] = 'x'; } break; }
    foreach ($a as &$w) { $total++; break; } }
$total = 0; $a = range(0, 11); deep($a, 400); show('deep', [$total], $a);
function level(&$a, $d) { global $out; foreach ($a as $k => &$v) { if ($d > 0 && $k === 0) level($a, $d - 1); elseif ($d === 0 && $k === 5) { for ($j = 0; $j < 6; $j++) unset($a[$j]); $a[] = 'x'; } $out[] = $k; } }
$out = []; $a = range(0, 9); level($a, 300); echo 'level: ', count($out), ' ', md5(json_encode($out)), ' ', json_encode($a), "\n";
// Loops that end early, then the array closes its holes.
function f1(&$a) { foreach ($a as &$v) { if ($v == 3) return; } }
function f2(&$a) { foreach ($a as &$v) { if ($v == 3) throw new Exception('e'); } }
function g(&$a) { foreach ($a as $k => &$v) { yield $k; } }
$a = range(0, 11); f1($a); try { f2($a); } catch (Exception) {} $g = g($a); $g->current(); $g->next(); $g->next();
$h = g($a); $h->current(); unset($h);
for ($j = 0; $j < 7; $j++) unset($a[$j]); $a[] = 'x'; $s = []; while ($g->valid()) { $s[] = $g->current(); $g->next(); } show('generator', $s, $a);
$a = range(0, 11); $f = new Fiber(function () use (&$a) { foreach ($a as $k => &$v) { Fiber::suspend($k); } });
$s = [$f->start()]; for ($j = 0; $j < 8; $j++) $s[] = $f->resume();
for ($j = 0; $j < 7; $j++) unset($a[$j]); $a[] = 'x'; while (!$f->isTerminated()) { $s[] = $f->resume(); } show('fiber', $s, $a);
$a = range(0, 11); $f = new Fiber(function () use (&$a) { foreach ($a as $k => &$v) { Fiber::suspend($k); } }); $f->start(); $f->resume(); unset($f);
for ($j = 0; $j < 7; $j++) unset($a[$j]); $a[] = 'x'; $s = []; foreach ($a as $k => &$v) $s[] = $k; unset($v); show('dead fiber', $s, $a);
// A queue the loop itself fills.
$q = [1]; $n = 0; foreach ($q as $k => &$v2) { unset($q[$k]); if (++$n < 5000) $q[] = $n; } unset($v2); show('queue', [$n, $k], $q);
$q = ['a' => 1, 'b' => 2]; $n = 0; foreach ($q as $k => &$v2) { unset($q[$k]); if (++$n < 5000) $q["k$n"] = $n; } unset($v2); show('queue map', [$n, $k], $q);
--EXPECT--
list holes 10 6: 0=0 1=1 2=2 3=3 4=4 5=5 6=6 7=7 8=8 9=9 10=x | {"6":6,"7":7,"8":8,"9":9,"10":"x"}
list holes ahead 10 6: 0=0 1=1 6=6 7=7 8=8 9=9 10=x 11=y | {"6":6,"7":7,"8":8,"9":9,"10":"x","11":"y"}
list holes 10 3: 0=0 1=1 2=2 3=3 4=4 5=5 6=6 7=7 8=8 9=9 10=x | {"3":3,"4":4,"5":5,"6":6,"7":7,"8":8,"9":9,"10":"x"}
list holes ahead 10 3: 0=0 1=1 3=3 4=4 5=5 6=6 7=7 8=8 9=9 10=x 11=y | {"3":3,"4":4,"5":5,"6":6,"7":7,"8":8,"9":9,"10":"x","11":"y"}
list holes 40 25: 0=0 1=1 2=2 3=3 4=4 5=5 6=6 7=7 8=8 9=9 10=10 11=11 12=12 13=13 14=14 15=15 16=16 17=17 18=18 19=19 20=20 21=21 22=22 23=23 24=24 25=25 26=26 27=27 28=28 29=29 30=30 31=31 32=32 33=33 34=34 35=35 36=36 37=37 38=38 39=39 40=x | {"25":25,"26":26,"27":27,"28":28,"29":29,"30":30,"31":31,"32":32,"33":33,"34":34,"35":35,"36":36,"37":37,"38":38,"39":39,"40":"x"}
list holes ahead 40 25: 0=0 1=1 25=25 26=26 27=27 28=28 29=29 30=30 31=31 32=32 33=33 34=34 35=35 36=36 37=37 38=38 39=39 40=x 41=y | {"25":25,"26":26,"27":27,"28":28,"29":29,"30":30,"31":31,"32":32,"33":33,"34":34,"35":35,"36":36,"37":37,"38":38,"39":39,"40":"x","41":"y"}
list shift at 1: 0=0 0=1 1=2 2=3 3=4 | [1,2,3,4]
list shift+append at 1: 0=0 0=1 1=2 2=3 3=4 4=n 5=o | [1,2,3,4,"n","o"]
list unshift at 1: 0=0 3=1 4=2 5=3 6=4 | ["p","q",0,1,2,3,4]
list pop at 1: 0=0 1=1 2=2 3=3 4=n | [0,1,2,3,"n"]
list sort at 1: 0=0 1=3 2=2 3=1 4=0 | [4,3,2,1,0]
list asort at 1: 0=0 3=3 2=2 1=1 0=0 | {"4":4,"3":3,"2":2,"1":1,"0":0}
list assign at 1: 0=0 0=s 1=t 2=u | ["s","t","u"]
d00acd66a8a63e84ed502b7688c0d110
list shift at 2: 0=0 1=1 1=2 2=3 3=4 | [1,2,3,4]
list shift+append at 2: 0=0 1=1 1=2 2=3 3=4 4=n 5=o | [1,2,3,4,"n","o"]
list unshift at 2: 0=0 1=1 4=2 5=3 6=4 | ["p","q",0,1,2,3,4]
list pop at 2: 0=0 1=1 2=2 3=3 4=n | [0,1,2,3,"n"]
list sort at 2: 0=0 1=1 2=2 3=1 4=0 | [4,3,2,1,0]
list asort at 2: 0=0 1=1 2=2 1=1 0=0 | {"4":4,"3":3,"2":2,"1":1,"0":0}
list assign at 2: 0=0 1=1 0=s 1=t 2=u | ["s","t","u"]
7a6d53461757ee404a4edb6fa53449ba
list shift at 3: 0=0 1=1 2=2 2=3 3=4 | [1,2,3,4]
list shift+append at 3: 0=0 1=1 2=2 2=3 3=4 4=n 5=o | [1,2,3,4,"n","o"]
list unshift at 3: 0=0 1=1 2=2 5=3 6=4 | ["p","q",0,1,2,3,4]
list pop at 3: 0=0 1=1 2=2 3=3 4=n | [0,1,2,3,"n"]
list sort at 3: 0=0 1=1 2=2 3=1 4=0 | [4,3,2,1,0]
list asort at 3: 0=0 1=1 2=2 1=1 0=0 | {"4":4,"3":3,"2":2,"1":1,"0":0}
list assign at 3: 0=0 1=1 2=2 0=s 1=t 2=u | ["s","t","u"]
81f5a21d09ee8e45cece7ada40415bbb
list shift at 4: 0=0 1=1 2=2 3=3 3=4 | [1,2,3,4]
list shift+append at 4: 0=0 1=1 2=2 3=3 3=4 4=n 5=o | [1,2,3,4,"n","o"]
list unshift at 4: 0=0 1=1 2=2 3=3 6=4 | ["p","q",0,1,2,3,4]
list pop at 4: 0=0 1=1 2=2 3=3 4=n | [0,1,2,3,"n"]
list sort at 4: 0=0 1=1 2=2 3=3 4=0 | [4,3,2,1,0]
list asort at 4: 0=0 1=1 2=2 3=3 0=0 | {"4":4,"3":3,"2":2,"1":1,"0":0}
list assign at 4: 0=0 1=1 2=2 3=3 0=s 1=t 2=u | ["s","t","u"]
de59fcd5392ad273d20cc49a16d64093
list shift at 5: 0=0 1=1 2=2 3=3 4=4 | [1,2,3,4]
list shift+append at 5: 0=0 1=1 2=2 3=3 4=4 5=o | [1,2,3,4,"n","o"]
list unshift at 5: 0=0 1=1 2=2 3=3 4=4 | ["p","q",0,1,2,3,4]
list pop at 5: 0=0 1=1 2=2 3=3 4=4 4=n | [0,1,2,3,"n"]
list sort at 5: 0=0 1=1 2=2 3=3 4=4 | [4,3,2,1,0]
list asort at 5: 0=0 1=1 2=2 3=3 4=4 | {"4":4,"3":3,"2":2,"1":1,"0":0}
list assign at 5: 0=0 1=1 2=2 3=3 4=4 0=s 1=t 2=u | ["s","t","u"]
40e49292c63e07f18448e87dbc962f54
list mixed keys shift: 3=a x=b 0=c y=d 1=n | {"x":"b","0":"c","y":"d","1":"n"}
list copy goes on: 0=0 1=1 2=2 3=3 4=4 z=z | {"0":0,"1":1,"2":2,"3":3,"4":4,"z":"z"}
list copy with holes goes on: 0=0 1=1 2=2 3=3 4=4 5=5 6=6 7=7 8=8 9=9 10=10 11=11 z=z | {"7":7,"8":8,"9":9,"10":10,"11":11,"z":"z"}
list own holes after a copy: 0=0 1=1 2=2 3=3 4=4 5=5 6=6 7=7 8=8 9=9 10=10 11=11 z=z | {"7":7,"8":8,"9":9,"10":10,"11":11,"z":"z"}
list back again: 0=0 1=1 2=2 3=3 4=4 | [0,1,2,3,4]
list other with pointer: 0=0 1=r 2=s | ["q","r","s"]
map holes 10 6: k0=0 k1=1 k2=2 k3=3 k4=4 k5=5 k6=6 k7=7 k8=8 k9=9 0=x | {"k6":6,"k7":7,"k8":8,"k9":9,"0":"x"}
map holes ahead 10 6: k0=0 k1=1 k6=6 k7=7 k8=8 k9=9 0=x 1=y | {"k6":6,"k7":7,"k8":8,"k9":9,"0":"x","1":"y"}
map holes 10 3: k0=0 k1=1 k2=2 k3=3 k4=4 k5=5 k6=6 k7=7 k8=8 k9=9 0=x | {"k3":3,"k4":4,"k5":5,"k6":6,"k7":7,"k8":8,"k9":9,"0":"x"}
map holes ahead 10 3: k0=0 k1=1 k3=3 k4=4 k5=5 k6=6 k7=7 k8=8 k9=9 0=x 1=y | {"k3":3,"k4":4,"k5":5,"k6":6,"k7":7,"k8":8,"k9":9,"0":"x","1":"y"}
map holes 40 25: k0=0 k1=1 k2=2 k3=3 k4=4 k5=5 k6=6 k7=7 k8=8 k9=9 k10=10 k11=11 k12=12 k13=13 k14=14 k15=15 k16=16 k17=17 k18=18 k19=19 k20=20 k21=21 k22=22 k23=23 k24=24 k25=25 k26=26 k27=27 k28=28 k29=29 k30=30 k31=31 k32=32 k33=33 k34=34 k35=35 k36=36 k37=37 k38=38 k39=39 0=x | {"k25":25,"k26":26,"k27":27,"k28":28,"k29":29,"k30":30,"k31":31,"k32":32,"k33":33,"k34":34,"k35":35,"k36":36,"k37":37,"k38":38,"k39":39,"0":"x"}
map holes ahead 40 25: k0=0 k1=1 k25=25 k26=26 k27=27 k28=28 k29=29 k30=30 k31=31 k32=32 k33=33 k34=34 k35=35 k36=36 k37=37 k38=38 k39=39 0=x 1=y | {"k25":25,"k26":26,"k27":27,"k28":28,"k29":29,"k30":30,"k31":31,"k32":32,"k33":33,"k34":34,"k35":35,"k36":36,"k37":37,"k38":38,"k39":39,"0":"x","1":"y"}
map shift at 1: k0=0 k1=1 k2=2 k3=3 k4=4 | {"k1":1,"k2":2,"k3":3,"k4":4}
map shift+append at 1: k0=0 k1=1 k2=2 k3=3 k4=4 0=n 1=o | {"k1":1,"k2":2,"k3":3,"k4":4,"0":"n","1":"o"}
map unshift at 1: k0=0 k1=1 k2=2 k3=3 k4=4 | {"0":"p","1":"q","k0":0,"k1":1,"k2":2,"k3":3,"k4":4}
map pop at 1: k0=0 k1=1 k2=2 k3=3 0=n | {"k0":0,"k1":1,"k2":2,"k3":3,"0":"n"}
map sort at 1: k0=0 1=3 2=2 3=1 4=0 | [4,3,2,1,0]
map asort at 1: k0=0 k3=3 k2=2 k1=1 k0=0 | {"k4":4,"k3":3,"k2":2,"k1":1,"k0":0}
map assign at 1: k0=0 0=s 1=t 2=u | ["s","t","u"]
cc387cc0875e9a58c33db1f2a07efef4
map shift at 2: k0=0 k1=1 k2=2 k3=3 k4=4 | {"k1":1,"k2":2,"k3":3,"k4":4}
map shift+append at 2: k0=0 k1=1 k2=2 k3=3 k4=4 0=n 1=o | {"k1":1,"k2":2,"k3":3,"k4":4,"0":"n","1":"o"}
map unshift at 2: k0=0 k1=1 k2=2 k3=3 k4=4 | {"0":"p","1":"q","k0":0,"k1":1,"k2":2,"k3":3,"k4":4}
map pop at 2: k0=0 k1=1 k2=2 k3=3 0=n | {"k0":0,"k1":1,"k2":2,"k3":3,"0":"n"}
map sort at 2: k0=0 k1=1 2=2 3=1 4=0 | [4,3,2,1,0]
map asort at 2: k0=0 k1=1 k2=2 k1=1 k0=0 | {"k4":4,"k3":3,"k2":2,"k1":1,"k0":0}
map assign at 2: k0=0 k1=1 0=s 1=t 2=u | ["s","t","u"]
055d5f9561e999b754ad42b02042ab64
map shift at 3: k0=0 k1=1 k2=2 k3=3 k4=4 | {"k1":1,"k2":2,"k3":3,"k4":4}
map shift+append at 3: k0=0 k1=1 k2=2 k3=3 k4=4 0=n 1=o | {"k1":1,"k2":2,"k3":3,"k4":4,"0":"n","1":"o"}
map unshift at 3: k0=0 k1=1 k2=2 k3=3 k4=4 | {"0":"p","1":"q","k0":0,"k1":1,"k2":2,"k3":3,"k4":4}
map pop at 3: k0=0 k1=1 k2=2 k3=3 0=n | {"k0":0,"k1":1,"k2":2,"k3":3,"0":"n"}
map sort at 3: k0=0 k1=1 k2=2 3=1 4=0 | [4,3,2,1,0]
map asort at 3: k0=0 k1=1 k2=2 k1=1 k0=0 | {"k4":4,"k3":3,"k2":2,"k1":1,"k0":0}
map assign at 3: k0=0 k1=1 k2=2 0=s 1=t 2=u | ["s","t","u"]
740b7e2d4868de98be6538bd06eac29a
map shift at 4: k0=0 k1=1 k2=2 k3=3 k4=4 | {"k1":1,"k2":2,"k3":3,"k4":4}
map shift+append at 4: k0=0 k1=1 k2=2 k3=3 k4=4 0=n 1=o | {"k1":1,"k2":2,"k3":3,"k4":4,"0":"n","1":"o"}
map unshift at 4: k0=0 k1=1 k2=2 k3=3 k4=4 | {"0":"p","1":"q","k0":0,"k1":1,"k2":2,"k3":3,"k4":4}
map pop at 4: k0=0 k1=1 k2=2 k3=3 0=n | {"k0":0,"k1":1,"k2":2,"k3":3,"0":"n"}
map sort at 4: k0=0 k1=1 k2=2 k3=3 4=0 | [4,3,2,1,0]
map asort at 4: k0=0 k1=1 k2=2 k3=3 k0=0 | {"k4":4,"k3":3,"k2":2,"k1":1,"k0":0}
map assign at 4: k0=0 k1=1 k2=2 k3=3 0=s 1=t 2=u | ["s","t","u"]
f7cbc80d7f299fd672e182b1fc2c68b1
map shift at 5: k0=0 k1=1 k2=2 k3=3 k4=4 | {"k1":1,"k2":2,"k3":3,"k4":4}
map shift+append at 5: k0=0 k1=1 k2=2 k3=3 k4=4 0=n 1=o | {"k1":1,"k2":2,"k3":3,"k4":4,"0":"n","1":"o"}
map unshift at 5: k0=0 k1=1 k2=2 k3=3 k4=4 | {"0":"p","1":"q","k0":0,"k1":1,"k2":2,"k3":3,"k4":4}
map pop at 5: k0=0 k1=1 k2=2 k3=3 k4=4 0=n | {"k0":0,"k1":1,"k2":2,"k3":3,"0":"n"}
map sort at 5: k0=0 k1=1 k2=2 k3=3 k4=4 | [4,3,2,1,0]
map asort at 5: k0=0 k1=1 k2=2 k3=3 k4=4 | {"k4":4,"k3":3,"k2":2,"k1":1,"k0":0}
map assign at 5: k0=0 k1=1 k2=2 k3=3 k4=4 0=s 1=t 2=u | ["s","t","u"]
9d62804006bd32d5b682ba42cbaa536d
map mixed keys shift: 3=a x=b 0=c y=d 1=n | {"x":"b","0":"c","y":"d","1":"n"}
map copy goes on: k0=0 k1=1 k2=2 k3=3 k4=4 z=z | {"k0":0,"k1":1,"k2":2,"k3":3,"k4":4,"z":"z"}
map copy with holes goes on: k0=0 k1=1 k2=2 k3=3 k4=4 k5=5 k6=6 k7=7 k8=8 k9=9 k10=10 k11=11 z=z | {"k7":7,"k8":8,"k9":9,"k10":10,"k11":11,"z":"z"}
map own holes after a copy: k0=0 k1=1 k2=2 k3=3 k4=4 k5=5 k6=6 k7=7 k8=8 k9=9 k10=10 k11=11 z=z | {"k7":7,"k8":8,"k9":9,"k10":10,"k11":11,"z":"z"}
map back again: k0=0 k1=1 k2=2 k3=3 k4=4 | {"k0":0,"k1":1,"k2":2,"k3":3,"k4":4}
map other with pointer: k0=0 1=r 2=s | ["q","r","s"]
frame copy: 1 2 3 4 5 6 | [1,2,3,4,5,6]
frame other: 1 2 8 9 | [7,8,9]
frame back: 1 2 3 4 5 | [1,2,3,4,5]
frame values: 1 2 3 4 5 | [1,2,3,4,5]
frame merge: 1 2 1 2 3 4 5 6 | [1,2,3,4,5,6]
nested: o0 0 1 2 3 4 5 6 7 8 9 10 11 12 13 o9 9 10 11 12 13 o10 9 10 11 12 13 o11 9 10 11 12 13 o12 9 10 11 12 13 o13 9 10 11 12 13 | {"9":9,"10":10,"11":11,"12":"x","13":"y"}
deep: 802 | {"9":9,"10":10,"11":11,"12":"x"}
level: 1811 65ff94aec4d69683ddefd8e72de0f1ec {"6":6,"7":7,"8":8,"9":9,"10":"x"}
generator: 2 7 8 9 10 11 12 | {"7":7,"8":8,"9":9,"10":10,"11":11,"12":"x"}
fiber: 0 1 2 3 4 5 6 7 8 9 10 11 12  | {"7":7,"8":8,"9":9,"10":10,"11":11,"12":"x"}
dead fiber: 7 8 9 10 11 12 | {"7":7,"8":8,"9":9,"10":10,"11":11,"12":"x"}
queue: 5000 4999 | []
queue map: 5001 k4999 | []
