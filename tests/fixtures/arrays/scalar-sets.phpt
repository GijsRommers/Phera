--TEST--
Scalar array set operations preserve keys, cursors, append history and fallback conversions
--FILE--
<?php
function show($a) {
    echo json_encode($a), " cursor=", json_encode(key($a));
    $a[] = 'tail';
    echo " append=",array_key_last($a),"\n";
}
$a = [0, "0", "00", "-0", 1, true, false, null, "", "1", "01", "1.0", "1e0", 63, 64, 127, 128, 191, 192, 255, 256, "256", -3, "-3", "x\0y", "x"];
$b = ["0", true, null, "64", "127", "192", 255, "256", -3, "x\0y"];
$c = [false, 0, "01", "1", "192", "255", "256", "x"];
show(array_unique($a));
show(array_diff($a, $b, [], $c));
show(array_intersect($a, $b, $c));
show(array_unique([PHP_INT_MIN, (string)PHP_INT_MIN, PHP_INT_MAX, (string)PHP_INT_MAX, '9223372036854775808']));
$first = [5=>'a', 'b', 'c', 'd', 'e'];
unset($first[9]);
next($first);
show(array_diff($first, ['a','d']));
show(array_intersect($first, ['a','c','d'], ['a','c']));
show(array_diff($first, [], []));
show(array_unique($first));
show(array_intersect($first, [], ['b']));
$map = ['a'=>'red',2=>'blue','e'=>'red',-1=>'green'];
show(array_unique($map));
show(array_intersect($map, ['red','blue'], ['red','green']));
show(array_diff($map, ['blue'], ['green']));
show(array_diff_assoc([10, '11', 9, "1"], ['10', 11, 0, true]));
show(array_intersect_assoc([10, '11', 9, "1"], ['10', 11, 0, true]));
$value = 'keep';
$input = [&$value, 'other', 'keep', 'different'];
$result = array_intersect($input, ['keep','other'], ['keep']);
$value = 'changed';
show($result);
class Word {
    function __toString() { echo "cast "; return "key"; }
}
show(array_diff(['key', 'other'], ['absent'], [new Word]));
show(array_unique(['key', new Word, 'tail']));
--EXPECT--
{"0":0,"2":"00","3":"-0","4":1,"6":false,"10":"01","11":"1.0","12":"1e0","13":63,"14":64,"15":127,"16":128,"17":191,"18":192,"19":255,"20":256,"22":-3,"24":"x\u0000y","25":"x"} cursor=0 append=26
{"2":"00","3":"-0","11":"1.0","12":"1e0","13":63,"16":128,"17":191} cursor=2 append=18
{"0":0,"1":"0","4":1,"5":true,"6":false,"7":null,"8":"","9":"1","18":192,"19":255,"20":256,"21":"256"} cursor=0 append=26
{"0":-9223372036854775808,"2":9223372036854775807,"4":"9223372036854775808"} cursor=0 append=5
{"6":"b","7":"c"} cursor=6 append=8
{"5":"a","7":"c"} cursor=7 append=10
{"5":"a","6":"b","7":"c","8":"d"} cursor=6 append=10
{"5":"a","6":"b","7":"c","8":"d"} cursor=5 append=9
[] cursor=null append=10
{"a":"red","2":"blue","-1":"green"} cursor="a" append=3
{"a":"red","e":"red"} cursor="a" append=3
{"a":"red","e":"red"} cursor="a" append=0
{"2":9} cursor=2 append=3
{"0":10,"1":"11","3":"1"} cursor=0 append=4
{"0":"changed","2":"keep"} cursor=0 append=4
cast {"1":"other"} cursor=1 append=2
cast {"0":"key","2":"tail"} cursor=0 append=3
