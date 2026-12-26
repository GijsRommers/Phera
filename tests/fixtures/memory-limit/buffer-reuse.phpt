--TEST--
Repeated buffer cleanup releases its storage and leaves room for the next write
--INI--
memory_limit=8M
--FILE--
<?php
$block = str_repeat('a', 256 * 1024);
ob_start();
for ($i = 0; $i < 64; ++$i) {
    echo $block;
    ob_clean();
}
ob_end_clean();
for ($i = 0; $i < 64; ++$i) {
    ob_start();
    echo $block;
    $result = ob_get_clean();
}
echo strlen($result), "\n";
?>
--EXPECT--
262144
