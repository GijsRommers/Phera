<?php
// Shared driver: runs a case at several loop counts, so the same code is seen
// cold (Tier 1) and hot (Tier 2). Paths in what a case prints or returns read
// %DIR%, so that the expected output does not depend on where the tests are.
error_reporting(E_ALL);
ini_set('display_errors', '1');

function t(string $name, callable $f, array $counts = [1, 3, 300, 5000]): void
{
    foreach ($counts as $n) {
        ob_start();
        try {
            $r = $f($n);
        } catch (\Throwable $e) {
            $r = get_class($e) . ':' . $e->getMessage() . '@' . $e->getLine();
        }
        $o = str_replace(__DIR__, '%DIR%', ob_get_clean());
        $shown = is_scalar($r) || $r === null ? var_export($r, true) : json_encode($r);
        $shown = str_replace(__DIR__, '%DIR%', $shown);
        echo "$name n=$n r=$shown out=", $n <= 3 ? "\n" . $o : md5($o) . ' ' . strlen($o), "\n";
    }
}
