--TEST--
A variable whose name is a text in braces is read like any other variable
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "<$message> "; return true; });
class Holder {
    public $value = 1;
    public static $shared = 2;
    function test() { return ${'this'}->value . self::${'shared'}; }
}
function test() {
    $a = 2;
    echo ${'a'} + ($a = 5), "\n";
    $name = 'a';
    $a = 2;
    echo $$name + ($a = 5), "\n";
    ${'zz'};
    echo ${'zz'} ?? 'none', "\n";
    ${'b'} = [1];
    ${'b'}[] = 2;
    foreach ([7] as ${'c'}) {}
    $d = &${'b'};
    unset(${'c'});
    echo json_encode([$b, $d, isset($c), ${'none'}]), "\n";
    ${'with space'} = 3;
    ${''} = 4;
    ${'5'} = 5;
    echo json_encode(get_defined_vars()), "\n";
    echo json_encode((fn() => ${'a'})()), "\n";
}
test();
echo (new Holder)->test(), "\n";
$_GET['x'] = 'get';
echo ${'_GET'}['x'], "\n";
$z = 1;
(function () { global ${'z'}; $z++; echo $z, ${'GLOBALS'}['z'], "\n"; })();
--EXPECT--
10
7
none
<Undefined variable $none> [[1,2],[1,2],false,null]
{"a":5,"name":"a","b":[1,2],"d":[1,2],"with space":3,"":4,"5":5}
5
12
get
22
