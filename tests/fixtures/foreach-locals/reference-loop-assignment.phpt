--TEST--
foreach by reference while its array is assigned
--FILE--
<?php
// A loop by reference starts again when its array is replaced, not when it stays.
function rounds(callable $change) { $list = [1, 2, 3]; $round = 0; foreach ($list as &$value) { if (++$round > 6) break; echo $value, ' '; $change($list); } echo "\n"; }
rounds(function (&$list) { $list = $list; });
$list = [1, 2, 3]; $round = 0;
foreach ($list as &$value) { if (++$round > 6) break; echo $value, ' '; $list = $list; } echo "\n"; unset($value);
function direct() {
    $list = [1, 2, 3]; $round = 0; foreach ($list as &$value) { if (++$round > 6) break; echo $value, ' '; $list = $list; } echo "\n"; unset($value);
    $list = [1, 2, 3]; $other = $list; $round = 0; foreach ($list as &$value) { if (++$round > 6) break; echo $value, ' '; $list = $other; } echo "\n"; unset($value);
    $list = [1, 2, 3]; $round = 0; foreach ($list as &$value) { if (++$round > 6) break; echo $value, ' '; $list = [4, 5]; } echo "\n";
}
direct();
--EXPECT--
1 2 3 
1 2 3 
1 2 3 
1 1 1 1 1 1 
1 4 4 4 4 4
