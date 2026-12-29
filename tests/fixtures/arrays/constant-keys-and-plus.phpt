--TEST--
Constant keys of small arrays, plus and concatenation on every kind of operand
--FILE--
<?php
// Constant keys of small arrays: found by address, by text, as an integer,
// or not at all.
function read(array $array): string {
    return json_encode([
        $array['name'] ?? 'none', $array['7'] ?? 'none', $array['07'] ?? 'none', $array[''] ?? 'none',
        isset($array['name']), isset($array['7']), empty($array['name']), array_key_exists('name', $array),
    ]) . "\n";
}
$made = substr('_name', 1);
echo read([]), read([1, 2]), read(['name' => 1]), read(['name' => null, '7' => 'seven', '07' => 'text', '' => 'empty']);
echo read([$made => 'made', substr('_7', 1) => 'int', substr('_07', 1) => 'made text']);
echo read([5 => 'a', 6 => 'b', 7 => 'c']), read(['other' => 0, 7 => 'mixed']);

echo "-- holes\n";
$array = ['name' => 1, 'b' => 2, 'c' => 3];
unset($array['name']);
echo read($array);
$array['name'] = 'again';
echo read($array), json_encode($array), "\n";
unset($array['name']);
$array[$made] = 'made again';
echo read($array), json_encode($array), "\n";

echo "-- more than eight keys, and back\n";
for ($i = 0; $i < 9; $i++) {
    $array["k$i"] = $i;
}
echo read($array);
while (count($array) > 3) {
    array_pop($array);
}
echo read($array);

echo "-- missing key and references\n";
set_error_handler(function ($level, $message) { echo "[$message]\n"; return true; });
$small = ['a' => 1];
var_dump($small['name']);
$value = 'first';
$small['name'] = &$value;
$value = 'second';
echo read($small);

echo "-- plus\n";
$left = ['a' => 1, 'name' => 'left'];
$right = ['name' => 'right', 'z' => 26];
$alias = &$left;
echo json_encode($left + $right), json_encode($right + $alias), json_encode([] + $right), json_encode([1, 2] + [3, 4, 5]), "\n";
$left = $left + $right;
$right = ['first' => 0] + $right;
echo json_encode($alias), json_encode($right), json_encode($right + $right), "\n";
echo 1.5 + 2, ' ', '3' + 4, ' ', null + 1, ' ', true + 1.25, ' ', PHP_INT_MAX + 1, "\n";
foreach ([[[1], 1], ['x', [1]], [null, [1]]] as [$a, $b]) {
    try {
        var_dump($a + $b);
    } catch (TypeError $error) {
        echo $error->getMessage(), "\n";
    }
}
echo '5 apples' + 3, "\n";

echo "-- concatenation\n";
$text = 'ab';
$copy = $text;
$text .= 'cd';
$text .= $text;
$text = $text . $copy . 12 . -3 . 1.5 . true . null . false;
echo $text, ' ', $copy, ' ', 1 . 2, ' ', '' . 7, ' ', 7 . '', "\n";
$shared = &$text;
$shared .= '!';
echo $text, "\n";
echo 'x' . [1], "\n";
$undefined = $missing . 'end';
$none .= 'start';
echo $undefined, $none, "\n";
final class Text { public function __toString(): string { echo '(called)'; return 'object'; } }
$object = new Text;
echo 'an ' . $object . '/' . $object, "\n";
$text = 'an ';
$text .= $object;
echo $text, "\n";

echo "-- what is replaced goes after the result is made\n";
final class Loud { public function __destruct() { echo "free\n"; } }
$sum = ['object' => new Loud];
$sum = [1] + [2];
echo "replaced\n";
$sum = ['object' => new Loud] + ['b' => 1];
$sum = 'text' . 'more';
echo "done\n";
--EXPECT--
["none","none","none","none",false,false,true,false]
["none","none","none","none",false,false,true,false]
[1,"none","none","none",true,false,false,true]
["none","seven","text","empty",false,true,true,true]
["made","int","made text","none",true,true,false,true]
["none","c","none","none",false,true,true,false]
["none","mixed","none","none",false,true,true,false]
-- holes
["none","none","none","none",false,false,true,false]
["again","none","none","none",true,false,false,true]
{"b":2,"c":3,"name":"again"}
["made again","none","none","none",true,false,false,true]
{"b":2,"c":3,"name":"made again"}
-- more than eight keys, and back
["made again","none","none","none",true,false,false,true]
["made again","none","none","none",true,false,false,true]
-- missing key and references
[Undefined array key "name"]
NULL
["second","none","none","none",true,false,false,true]
-- plus
{"a":1,"name":"left","z":26}{"name":"right","z":26,"a":1}{"name":"right","z":26}[1,2,5]
{"a":1,"name":"left","z":26}{"first":0,"name":"right","z":26}{"first":0,"name":"right","z":26}
3.5 7 1 2.25 9.2233720368548E+18
Unsupported operand types: array + int
Unsupported operand types: string + array
Unsupported operand types: null + array
[A non-numeric value encountered]
8
-- concatenation
abcdabcdab12-31.51 ab 12 7 7
abcdabcdab12-31.51!
[Array to string conversion]
xArray
[Undefined variable $missing]
[Undefined variable $none]
endstart
(called)(called)an object/object
(called)an object
-- what is replaced goes after the result is made
free
replaced
free
done
