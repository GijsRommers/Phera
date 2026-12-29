--TEST--
Plain unserialize options respect depth, class restrictions and fallback effects
--FILE--
<?php
class Wake {
    public function __wakeup() { echo "wake\n"; }
}
$data = [["O:5:\"Dummy\";\0R:2;r:3;"]];
$wire = serialize($data);
foreach ([true, false] as $allow) {
    $options = ['allowed_classes' => $allow, 'max_depth' => 2];
    var_dump(unserialize($wire, $options) === $data);
    echo get_class(unserialize(serialize(new Wake), $options)), "\n";
}
set_error_handler(function ($level, $message) { echo $message, "\n"; });
var_dump(unserialize($wire, ['max_depth' => 1]));
var_dump(unserialize("i:7;extra", ['allowed_classes' => false]));
restore_error_handler();
$a = unserialize('a:2:{i:0;i:1;i:1;R:2;}', ['allowed_classes' => false]);
$a[0] = 9;
echo $a[1], "\n";
foreach ([['max_depth' => -1], ['allowed_classes' => 1]] as $options) {
    try { unserialize($wire, $options); }
    catch (Throwable $e) { echo get_class($e), "\n"; }
}
?>
--EXPECT--
bool(true)
wake
Wake
bool(true)
__PHP_Incomplete_Class
unserialize(): Maximum depth of 1 exceeded. The depth limit can be changed using the max_depth unserialize() option or the unserialize_max_depth ini setting
unserialize(): Error at offset 14 of 49 bytes
bool(false)
unserialize(): Extra data starting at offset 4 of 9 bytes
int(7)
9
ValueError
TypeError
