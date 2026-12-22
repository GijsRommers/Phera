--TEST--
String offset cast occurred warning for bool, null and float offsets;
isset/empty/?? modes; illegal and whitespace-padded string keys
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
foreach ([false, true, null, 1.5, 1, 'x', '1x', ' 1'] as $v) {
    $name = var_export($v, true);
    echo "read $name: ";
    try { $r = 'abc'[$v]; echo json_encode($r), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    echo "write $name: ";
    try { $s = 'abc'; $s[$v] = 'x'; echo json_encode($s), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    echo "isset $name: ";
    try { var_export(isset('abc'[$v])); echo "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    echo "empty $name: ";
    try { var_export(empty('abc'[$v])); echo "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    echo "?? $name: ";
    try { echo json_encode('abc'[$v] ?? 'd'), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
}
// array, object and resource keys
foreach ([['array', []], ['stdClass', new stdClass], ['resource', fopen('php://memory', 'r')]] as [$name, $v]) {
    echo "read $name: ";
    try { $r = 'abc'[$v]; echo json_encode($r), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    echo "isset $name: ";
    try { var_export(isset('abc'[$v])); echo "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    echo "?? $name: ";
    try { echo json_encode('abc'[$v] ?? 'd'), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
}
?>
--EXPECTF--
read false: [String offset cast occurred] "a"
write false: [String offset cast occurred] "xbc"
isset false: true
empty false: false
?? false: "a"
read true: [String offset cast occurred] "b"
write true: [String offset cast occurred] "axc"
isset true: true
empty true: false
?? true: "b"
read NULL: [String offset cast occurred] "a"
write NULL: [String offset cast occurred] "xbc"
isset NULL: true
empty NULL: false
?? NULL: "a"
read 1.5: [String offset cast occurred] "b"
write 1.5: [String offset cast occurred] "axc"
isset 1.5: [Implicit conversion from float 1.5 to int loses precision] true
empty 1.5: [Implicit conversion from float 1.5 to int loses precision] false
?? 1.5: "b"
read 1: "b"
write 1: "axc"
isset 1: true
empty 1: false
?? 1: "b"
read 'x': TypeError Cannot access offset of type string on string
write 'x': TypeError Cannot access offset of type string on string
isset 'x': false
empty 'x': true
?? 'x': "d"
read '1x': [Illegal string offset "1x"] "b"
write '1x': [Illegal string offset "1x"] "axc"
isset '1x': false
empty '1x': true
?? '1x': [Illegal string offset "1x"] "b"
read ' 1': "b"
write ' 1': "axc"
isset ' 1': true
empty ' 1': false
?? ' 1': "b"
read array: TypeError Cannot access offset of type array on string
isset array: false
?? array: TypeError Cannot access offset of type array on string
read stdClass: TypeError Cannot access offset of type stdClass on string
isset stdClass: false
?? stdClass: TypeError Cannot access offset of type stdClass on string
read resource: TypeError Cannot access offset of type resource on string
isset resource: false
?? resource: TypeError Cannot access offset of type resource on string
