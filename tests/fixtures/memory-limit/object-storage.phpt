--TEST--
SplObjectStorage holds live objects under a finite budget and releases them on drop
--INI--
memory_limit=16M
--FILE--
<?php
for ($j = 0; $j < 3; ++$j) {
    $storage = new SplObjectStorage();
    for ($i = 0; $i < 80000; ++$i) {
        $storage[new stdClass()] = $i;
    }
    echo count($storage), "\n";
    unset($storage);
}
?>
--EXPECT--
80000
80000
80000
