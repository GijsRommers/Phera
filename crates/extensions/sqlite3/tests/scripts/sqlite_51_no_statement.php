<?php
// SQL without a statement is prepared, and does nothing.
$db = new SQLite3(':memory:');
foreach ([false, true] as $x) { $db->enableExceptions($x);
foreach (['', '-- only', ';'] as $sql) {
    echo json_encode($sql), "\n";
    foreach (['query', 'querySingle', 'exec', 'prepare'] as $m) {
        try { $r = $db->$m($sql); var_dump(is_object($r) ? get_class($r) : $r); } catch (Throwable $e) { echo get_class($e), ' ', $e->getCode(), ' ', $e->getMessage(), "\n"; }
        echo $db->lastErrorCode(), ' ', $db->lastErrorMsg(), "\n";
    }
    if ($r) foreach (['paramCount', 'readOnly', 'getSQL', 'reset', 'clear', 'execute', 'close'] as $m) {
        try { var_dump($r->$m()); } catch (Throwable $e) { echo $m, ' ', get_class($e), ' ', $e->getCode(), ' ', $e->getMessage(), "\n"; }
    }
}
try { var_dump($r->bindValue(1, 2)); } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
}
