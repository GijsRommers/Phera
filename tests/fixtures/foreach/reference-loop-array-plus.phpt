--TEST--
foreach by reference goes on in the sum when the array is added to
--FILE--
<?php
function show($n, $s, $a) { echo "$n: ", implode(' ', $s), ' | ', json_encode($a), "\n"; }
function plus($n, $a, $b, $at) {
    $s = []; $i = 0;
    foreach ($a as $k => &$v) { $s[] = "$k=$v"; if (++$i == $at) $a += $b; if ($i > 20) break; }
    unset($v); show("$n += at $at", $s, $a);
}
function sum($n, $a, $b, $at) {
    $s = []; $i = 0;
    foreach ($a as $k => &$v) { $s[] = "$k=$v"; if (++$i == $at) $a = $a + $b; if ($i > 20) break; }
    unset($v); show("$n + at $at", $s, $a);
}
function element($n, $a, $b, $at) {
    $h = ['x' => $a]; $s = []; $i = 0;
    foreach ($h['x'] as $k => &$v) { $s[] = "$k=$v"; if (++$i == $at) $h['x'] += $b; if ($i > 20) break; }
    unset($v); show("$n element at $at", $s, $h['x']);
}
$cases = [
    'longer list' => [[1, 2, 3], [9, 9, 9, 4, 5]], 'shorter list' => [[1, 2, 3], [9]],
    'string keys' => [[1, 2, 3], ['a' => 7, 1 => 8, 'b' => 6]], 'map' => [['a' => 1, 'b' => 2], ['c' => 3, 'a' => 0]],
    'high keys' => [[1, 2], [7 => 'x', 9 => 'y']], 'empty right' => [[1, 2, 3], []], 'one' => [[1], [5, 6]],
    'offset' => [[3 => 'a', 4 => 'b'], [3 => 'z', 4 => 'z', 5 => 'c']],
];
foreach ($cases as $n => [$a, $b]) foreach ([1, 2, 3] as $at) { plus($n, $a, $b, $at); sum($n, $a, $b, $at); element($n, $a, $b, $at); }
foreach ([[1], [1, 2]] as $c) foreach ([[5, 6], ['k' => 5, 6], [3 => 'x', 20 => 'y']] as $b) {
    $s = []; $i = 0; $a = $c;
    foreach ($a as $k => &$v) { $s[] = "$k=$v"; unset($a[$k]); if (++$i == count($c)) $a += $b; if ($i > 9) break; }
    unset($v); show('emptied +=', $s, $a);
}
--EXPECT--
longer list += at 1: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
longer list + at 1: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
longer list element at 1: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
longer list += at 2: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
longer list + at 2: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
longer list element at 2: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
longer list += at 3: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
longer list + at 3: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
longer list element at 3: 0=1 1=2 2=3 3=4 4=5 | [1,2,3,4,5]
shorter list += at 1: 0=1 1=2 2=3 | [1,2,3]
shorter list + at 1: 0=1 1=2 2=3 | [1,2,3]
shorter list element at 1: 0=1 1=2 2=3 | [1,2,3]
shorter list += at 2: 0=1 1=2 2=3 | [1,2,3]
shorter list + at 2: 0=1 1=2 2=3 | [1,2,3]
shorter list element at 2: 0=1 1=2 2=3 | [1,2,3]
shorter list += at 3: 0=1 1=2 2=3 | [1,2,3]
shorter list + at 3: 0=1 1=2 2=3 | [1,2,3]
shorter list element at 3: 0=1 1=2 2=3 | [1,2,3]
string keys += at 1: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
string keys + at 1: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
string keys element at 1: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
string keys += at 2: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
string keys + at 2: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
string keys element at 2: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
string keys += at 3: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
string keys + at 3: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
string keys element at 3: 0=1 1=2 2=3 a=7 b=6 | {"0":1,"1":2,"2":3,"a":7,"b":6}
map += at 1: a=1 b=2 c=3 | {"a":1,"b":2,"c":3}
map + at 1: a=1 b=2 c=3 | {"a":1,"b":2,"c":3}
map element at 1: a=1 b=2 c=3 | {"a":1,"b":2,"c":3}
map += at 2: a=1 b=2 c=3 | {"a":1,"b":2,"c":3}
map + at 2: a=1 b=2 c=3 | {"a":1,"b":2,"c":3}
map element at 2: a=1 b=2 c=3 | {"a":1,"b":2,"c":3}
map += at 3: a=1 b=2 | {"a":1,"b":2}
map + at 3: a=1 b=2 | {"a":1,"b":2}
map element at 3: a=1 b=2 | {"a":1,"b":2}
high keys += at 1: 0=1 1=2 7=x 9=y | {"0":1,"1":2,"7":"x","9":"y"}
high keys + at 1: 0=1 1=2 7=x 9=y | {"0":1,"1":2,"7":"x","9":"y"}
high keys element at 1: 0=1 1=2 7=x 9=y | {"0":1,"1":2,"7":"x","9":"y"}
high keys += at 2: 0=1 1=2 7=x 9=y | {"0":1,"1":2,"7":"x","9":"y"}
high keys + at 2: 0=1 1=2 7=x 9=y | {"0":1,"1":2,"7":"x","9":"y"}
high keys element at 2: 0=1 1=2 7=x 9=y | {"0":1,"1":2,"7":"x","9":"y"}
high keys += at 3: 0=1 1=2 | [1,2]
high keys + at 3: 0=1 1=2 | [1,2]
high keys element at 3: 0=1 1=2 | [1,2]
empty right += at 1: 0=1 1=2 2=3 | [1,2,3]
empty right + at 1: 0=1 1=2 2=3 | [1,2,3]
empty right element at 1: 0=1 1=2 2=3 | [1,2,3]
empty right += at 2: 0=1 1=2 2=3 | [1,2,3]
empty right + at 2: 0=1 1=2 2=3 | [1,2,3]
empty right element at 2: 0=1 1=2 2=3 | [1,2,3]
empty right += at 3: 0=1 1=2 2=3 | [1,2,3]
empty right + at 3: 0=1 1=2 2=3 | [1,2,3]
empty right element at 3: 0=1 1=2 2=3 | [1,2,3]
one += at 1: 0=1 1=6 | [1,6]
one + at 1: 0=1 1=6 | [1,6]
one element at 1: 0=1 1=6 | [1,6]
one += at 2: 0=1 | [1]
one + at 2: 0=1 | [1]
one element at 2: 0=1 | [1]
one += at 3: 0=1 | [1]
one + at 3: 0=1 | [1]
one element at 3: 0=1 | [1]
offset += at 1: 3=a 4=b 5=c | {"3":"a","4":"b","5":"c"}
offset + at 1: 3=a 4=b 5=c | {"3":"a","4":"b","5":"c"}
offset element at 1: 3=a 4=b 5=c | {"3":"a","4":"b","5":"c"}
offset += at 2: 3=a 4=b 5=c | {"3":"a","4":"b","5":"c"}
offset + at 2: 3=a 4=b 5=c | {"3":"a","4":"b","5":"c"}
offset element at 2: 3=a 4=b 5=c | {"3":"a","4":"b","5":"c"}
offset += at 3: 3=a 4=b | {"3":"a","4":"b"}
offset + at 3: 3=a 4=b | {"3":"a","4":"b"}
offset element at 3: 3=a 4=b | {"3":"a","4":"b"}
emptied +=: 0=1 0=5 1=6 | []
emptied +=: 0=1 k=5 0=6 | []
emptied +=: 0=1 3=x 20=y | []
emptied +=: 0=1 1=2 0=5 1=6 | []
emptied +=: 0=1 1=2 k=5 0=6 | []
emptied +=: 0=1 1=2 3=x 20=y | []
