--TEST--
Repeated JSON objects preserve key order and separate on mutation
--FILE--
<?php
$text = '{"a":1,"b":2,"c":3,"d":4,"e":5,"f":6,"g":7,"h":8,"i":9,"j":10}';
$rows = json_decode("[$text,$text,$text]", true);
unset($rows[1]['b']);
$rows[1]['k'] = 11;
$rows[2]['a'] = 12;
echo json_encode($rows), "\n";
$packed = [-2 => 'a', 'b', 'c', 'd'];
unset($packed[-1]);
echo json_encode($packed, JSON_FORCE_OBJECT), "\n";
class ToRow implements JsonSerializable {
    public function jsonSerialize(): mixed {
        echo "once\n";
        return ['n' => 3];
    }
}
$rows[1]['a'] = new ToRow();
echo json_encode([$packed, $rows[1]]), "\n";
?>
--EXPECT--
[{"a":1,"b":2,"c":3,"d":4,"e":5,"f":6,"g":7,"h":8,"i":9,"j":10},{"a":1,"c":3,"d":4,"e":5,"f":6,"g":7,"h":8,"i":9,"j":10,"k":11},{"a":12,"b":2,"c":3,"d":4,"e":5,"f":6,"g":7,"h":8,"i":9,"j":10}]
{"-2":"a","0":"c","1":"d"}
once
[{"-2":"a","0":"c","1":"d"},{"a":{"n":3},"c":3,"d":4,"e":5,"f":6,"g":7,"h":8,"i":9,"j":10,"k":11}]
