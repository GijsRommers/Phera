--TEST--
Traces that are gone no longer count for memory_limit
--INI--
memory_limit=16M
--FILE--
<?php
function f($level) {
    for ($i = 0; $i < 2; $i++) {
        try {
            throw new Exception;
        } catch (Exception $exception) {
            $frames = count($exception->getTrace());
        }
        unset($exception);
    }
    return $level === 0 ? $frames : f($level - 1);
}
echo f(1500), "\n";
--EXPECTF--
1501
