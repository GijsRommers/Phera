--TEST--
array_chunk preserves keys and live aliases across short final chunks
--FILE--
<?php
$shared = 3;
$source = [1, &$shared, ['value' => 7], 4, 5];
$plain = array_chunk($source, 2);
$kept = array_chunk($source, 2, true);
$plain[0][1] = 33;
$plain[1][0]['value'] = 77;
$kept[1][] = 'tail';
echo json_encode([$source, $plain, $kept]), "\n";
unset($source[0], $source[3]);
echo json_encode(array_chunk($source, 2)), "\n";
echo json_encode(array_chunk($source, 2, true)), "\n";
$map = ['name'=>'a', -2=>'b', '02'=>'c', 6=>'d', '5'=>'e'];
echo json_encode(array_chunk($map, 3)), "\n";
echo json_encode(array_chunk($map, 3, true)), "\n";
echo json_encode(array_chunk($map, PHP_INT_MAX)), "\n";
echo json_encode(array_chunk([], PHP_INT_MAX)), "\n";
try { array_chunk([], 0); } catch (ValueError $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
[[1,33,{"value":7},4,5],[[1,33],[{"value":77},4],[5]],[[1,33],{"2":{"value":7},"3":4,"4":"tail"},{"4":5}]]
[[33,{"value":7}],[5]]
[{"1":33,"2":{"value":7}},{"4":5}]
[["a","b","c"],["d","e"]]
[{"name":"a","-2":"b","02":"c"},{"6":"d","5":"e"}]
[["a","b","c","d","e"]]
[]
array_chunk(): Argument #2 ($length) must be greater than 0
