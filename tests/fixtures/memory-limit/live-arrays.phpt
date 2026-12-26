--TEST--
Shared arrays release their copies, including indexes grown by nested writes
--INI--
memory_limit=16M
--FILE--
<?php
$source = range(0, 4095);
$source['end'] = true;
for ($i = 0; $i < 100; ++$i) {
    $copy = $source;
    for ($k = 4096; $k < 4300; ++$k) {
        $copy[$k]['value'] = $k;
    }
    unset($copy);
}
echo count($source), ' ', $source[4095], "\n";
?>
--EXPECT--
4097 4095
