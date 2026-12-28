--TEST--
Keyed literals resume before a warning, repeated key, alias or callback
--FILE--
<?php
function fields($n) {
    $items = [$n];
    $row = ['id' => $n, 'items' => $items, 'ok' => true, 'missing' => null,
            'name' => 'abc', '04' => $n, 'x' => 6, 'y' => 7, 'z' => 8,
            'id' => 99, '4' => $n, $n];
    $items[] = 2;
    echo json_encode($row), "\n";
}
fields(1);

function nested($x) {
    return ['x' => $x, 'y' => 2];
}
function interrupted($n) {
    set_error_handler(function ($level, $message) use (&$n) {
        echo $message, "\n";
        $n = 8;
        return true;
    });
    $row = ['first' => 1, 'second' => 2, 'missing' => $missing,
            'after' => $n, 'nested' => nested($n), 'ref' => &$n];
    restore_error_handler();
    $n = 9;
    echo json_encode($row), "\n";
}
interrupted(3);

class Item {
    function __construct(public $id) {}
    function __destruct() { echo "drop $this->id\n"; }
}
function replace($item) {
    return ['key' => $item, 'other' => 0, 'key' => new Item(2)];
}
$row = replace(new Item(1));
echo $row['key']->id, "\n";
unset($row);
?>
--EXPECT--
{"id":99,"items":[1],"ok":true,"missing":null,"name":"abc","04":1,"x":6,"y":7,"z":8,"4":1,"5":1}
Undefined variable $missing
{"first":1,"second":2,"missing":null,"after":8,"nested":{"x":8,"y":2},"ref":9}
drop 1
2
drop 2
