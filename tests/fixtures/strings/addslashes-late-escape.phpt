--TEST--
addslashes retains only the expanded string when the last byte needs escaping
--INI--
memory_limit=12M
--FILE--
<?php
$input = str_repeat("a", 768 * 1024 - 1) . "'";
$results = [];
for ($i = 0; $i < 8; ++$i) {
    $results[] = addslashes($input);
}
echo count($results), " ", strlen($results[5]), " ", bin2hex(substr($results[5], -3)), "\n";
--EXPECT--
8 786433 615c27
