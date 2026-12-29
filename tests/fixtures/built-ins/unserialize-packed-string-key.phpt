--TEST--
A serialized numeric string key starts a packed row even with tag-like string data
--INI--
memory_limit=32M
--FILE--
<?php
$row = 'a:64:{s:1:"0";i:7;';
for ($i = 1; $i < 64; ++$i) $row .= "i:$i;i:7;";
$row .= '}';
foreach (['O:', 'zz'] as $tail) {
    $s = 'a:8001:{';
    for ($i = 0; $i < 8000; ++$i) $s .= "i:$i;" . $row;
    $s .= 'i:8000;s:2:"' . $tail . '";}';
    $path = tempnam(sys_get_temp_dir(), 'wire');
    file_put_contents($path, $s);
    unset($s);
    $s = file_get_contents($path);
    unlink($path);
    $v = unserialize($s, ['allowed_classes' => false, 'max_depth' => 4]);
    echo count($v), " ", count($v[0]), " ", $v[8000], "\n";
    unset($v, $s);
}
?>
--EXPECT--
8001 64 O:
8001 64 zz
