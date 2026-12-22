--TEST--
String offset cast occurred warning for bool, null and float offsets
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
foreach ([false, true, null, 1.5, 1, 'x'] as $v) {
    $name = var_export($v, true);
    echo "read $name: ";
    try { $r = 'abc'[$v]; echo json_encode($r), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    echo "write $name: ";
    try { $s = 'abc'; $s[$v] = 'x'; echo json_encode($s), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
}
?>
--EXPECTF--
read false: [String offset cast occurred] "a"
write false: [String offset cast occurred] "xbc"
read true: [String offset cast occurred] "b"
write true: [String offset cast occurred] "axc"
read NULL: [String offset cast occurred] "a"
write NULL: [String offset cast occurred] "xbc"
read 1.5: [String offset cast occurred] "b"
write 1.5: [String offset cast occurred] "axc"
read 1: "b"
write 1: "axc"
read 'x': TypeError Cannot access offset of type string on string
write 'x': TypeError Cannot access offset of type string on string
