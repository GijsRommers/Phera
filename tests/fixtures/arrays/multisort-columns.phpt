--TEST--
array_multisort orders scalar columns, preserves references and reaches objects only on ties
--FILE--
<?php
$source = [9007199254740993, 9007199254740992, 1, 1];
foreach ([SORT_REGULAR, SORT_NUMERIC] as $flags) {
    $rank = $source;
    $name = ['b', 'a', 'tie', 'tie'];
    $id = ['first'=>0, 7=>1, 'third'=>2, -1=>3];
    next($rank);
    array_multisort($rank, SORT_DESC, $flags, $name, SORT_STRING, $id, SORT_DESC);
    $id[] = 4;
    echo json_encode([$rank, key($rank), $name, $id]), "\n";
}
foreach ([SORT_REGULAR, SORT_STRING, SORT_STRING | SORT_FLAG_CASE, SORT_NATURAL, SORT_LOCALE_STRING, SORT_LOCALE_STRING | SORT_FLAG_CASE] as $flag) {
    $a = ['10', '2', '02', 'a10', 'a2', 'A2', "a\0b", 'a'];
    $b = range(0, 7);
    array_multisort($a, $flag, $b, SORT_DESC);
    echo json_encode([$a, $b]), "\n";
}
$binary = "z\0a";
$words = ["z\0b", &$binary, 'z', 10, 'A', 'a'];
array_multisort($words, SORT_LOCALE_STRING | SORT_FLAG_CASE);
echo json_encode($words), "\n";
$ref = 2;
$a = [3, &$ref, 1];
$b = [8=>'a', 9=>'b', 10=>'c'];
$copy = $a;
array_multisort($a, $b);
$ref = 7;
$b[] = 'd';
echo json_encode([$a, $b, $copy]), "\n";
$rank = [1, 1, 1, 1];
$label = ['z'=>'x', 'a'=>'x', 'b'=>'x', 'c'=>'x'];
array_multisort($rank, SORT_DESC, $label, SORT_DESC);
echo json_encode($label), "\n";
class Stop {
    public function __toString(): string {
        echo "compared\n";
        throw new Exception('stop');
    }
}
$rank = [2, 1];
$payload = [new Stop, 'ok'];
array_multisort($rank, $payload, SORT_STRING);
echo json_encode([$rank, $payload]), "\n";
$rank = [1, 1];
try {
    array_multisort($rank, $payload, SORT_STRING);
} catch (Exception $e) {
    echo $e->getMessage(), ' ', json_encode([$rank, $payload]), "\n";
}
--EXPECT--
[[9007199254740993,9007199254740992,1,1],0,["b","a","tie","tie"],{"first":0,"0":1,"1":3,"third":2,"4":4}]
[[9007199254740992,9007199254740993,1,1],0,["a","b","tie","tie"],{"0":1,"first":0,"1":3,"third":2,"4":4}]
[["02","2","10","A2","a","a\u0000b","a10","a2"],[2,1,0,5,7,6,3,4]]
[["02","10","2","A2","a","a\u0000b","a10","a2"],[2,0,1,5,7,6,3,4]]
[["02","10","2","a","a\u0000b","a10","A2","a2"],[2,0,1,7,6,3,5,4]]
[["02","2","10","A2","a","a\u0000b","a2","a10"],[2,1,0,5,7,6,4,3]]
[["02","10","2","A2","a","a\u0000b","a10","a2"],[2,0,1,5,7,6,3,4]]
[["02","10","2","A2","a","a\u0000b","a10","a2"],[2,0,1,5,7,6,3,4]]
[10,"A","a","z\u0000b","z\u0000a","z"]
[[1,7,3],["c","b","a","d"],[3,7,1]]
{"z":"x","a":"x","b":"x","c":"x"}
[[1,2],["ok",{}]]
compared
stop [[1,1],["ok",{}]]
