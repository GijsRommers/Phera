--TEST--
The callback of an output buffer runs without the globals that owned an object, and with new object ids
--FILE--
<?php
class P {}
$freed = new P;
$kept = new P;
$shared = new P;
$alias = $shared;
$weak = WeakReference::create($kept);
unset($freed);
ob_start(function ($text) use ($weak) {
    $a = new P;
    $id = spl_object_id($a);
    unset($a);
    $b = new P;
    return $text
        . 'owner ' . ($weak->get() === null ? 'gone' : 'there')
        . ', kept ' . (isset($GLOBALS['kept']) ? 'set' : 'unset')
        . ', shared ' . (isset($GLOBALS['shared']) ? 'set' : 'unset')
        . ", ids $id " . spl_object_id($b);
});
echo "script ends\n";
--EXPECT--
script ends
owner gone, kept unset, shared set, ids 5 6
