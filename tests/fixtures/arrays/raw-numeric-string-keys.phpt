--TEST--
String keys that name an integer but were stored as they are
--FILE--
<?php
// Some functions keep a string that names an integer as it is, and PHP
// does not find it under that key.
function look(string $what, array $a): void
{
    $k = "42";
    echo $what, ': ', json_encode([
        isset($a["42"]), isset($a[$k]), array_key_exists("42", $a), array_key_exists($k, $a),
        $a["42"] ?? 'missing', $a[$k] ?? 'missing', $a[42] ?? 'missing', count($a),
    ]), "\n";
}

${"42"} = "raw";
$a = compact("42");
look('compact', $a);
$a[42] = "integer";
look('with 42', $a);
$b = compact("42");
$b["42"] = "written";
look('written', $b);
for ($i = 0; $i < 7; ++$i) {
    $a["field$i"] = $i;
    $a["field$i"]++;
}
look('large', $a);

$c = compact("42");
look('plus', $c + [42 => 'right']);
look('plus, turned', [42 => 'left'] + $c);
$c += ['name' => 1];
look('plus assign', $c);
unset($c["42"]);
look('unset', $c);

${"-1"} = "minus";
${"0"} = "zero";
${"9223372036854775807"} = "max";
${"-9223372036854775808"} = "min";
${"007"} = "bond";
${"-0"} = "minus zero";
${"9223372036854775808"} = "too large";
$d = compact("-1", "0", "9223372036854775807", "-9223372036854775808", "007", "-0", "9223372036854775808");
echo json_encode([
    $d["-1"] ?? 'missing',
    $d["0"] ?? 'missing',
    $d["9223372036854775807"] ?? 'missing',
    $d["-9223372036854775808"] ?? 'missing',
    $d["007"] ?? 'missing',
    $d["-0"] ?? 'missing',
    $d["9223372036854775808"] ?? 'missing',
]), "\n";

$object = new stdClass;
$object->{"42"} = "property";
$object->name = "text";
look('cast', (array) $object);
look('get_object_vars', get_object_vars($object));
look('ArrayObject', (@new ArrayObject($object))->getArrayCopy());
look('ArrayIterator', iterator_to_array(@new ArrayIterator($object)));
$list = new ArrayObject(compact("42"));
var_dump(isset($list["42"]), $list["42"] ?? 'missing');
--EXPECT--
compact: [false,false,false,false,"missing","missing","missing",1]
with 42: [true,true,true,true,"integer","integer","integer",2]
written: [true,true,true,true,"written","written","written",2]
large: [true,true,true,true,"integer","integer","integer",9]
plus: [true,true,true,true,"right","right","right",2]
plus, turned: [true,true,true,true,"left","left","left",2]
plus assign: [false,false,false,false,"missing","missing","missing",2]
unset: [false,false,false,false,"missing","missing","missing",2]
["missing","missing","missing","missing","bond","minus zero","too large"]
cast: [true,true,true,true,"property","property","property",2]
get_object_vars: [true,true,true,true,"property","property","property",2]
ArrayObject: [false,false,false,false,"missing","missing","missing",2]
ArrayIterator: [true,true,true,true,"property","property","property",2]
bool(false)
string(7) "missing"
