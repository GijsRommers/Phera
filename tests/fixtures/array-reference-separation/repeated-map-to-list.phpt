--TEST--
Repeated string key insertion and shift on an array property keep storage bounded
--FILE--
<?php
class Bucket { public array $items = [1]; }
$bucket = new Bucket();
for ($i = 0; $i < 60; $i++) {
    $bucket->items['field'] = $i;
    unset($bucket->items['field']);
    $bucket->items[] = $i;
    array_shift($bucket->items);
}
echo json_encode($bucket->items), "\n";
--EXPECT--
[59]
