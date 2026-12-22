<?php
// PHP reports a closed statement as a closed database.
$db = new SQLite3(':memory:');
foreach (['SELECT ?', '-- x'] as $sql) {
    $r = $db->prepare($sql); $r->close(); $v = 1;
    foreach (['paramCount'=>[], 'readOnly'=>[], 'getSQL'=>[], 'reset'=>[], 'clear'=>[], 'execute'=>[], 'close'=>[], 'busy'=>[], 'explain'=>[], 'bindValue'=>[1,2], 'bindParam'=>[1,&$v]] as $m => $a) {
        try { echo "$m ", var_export($r->$m(...$a), true), "\n"; } catch (Throwable $e) { echo $m, ' ', get_class($e), ' ', $e->getMessage(), "\n"; }
    }
}
$u = (new ReflectionClass('SQLite3Stmt'))->newInstanceWithoutConstructor();
foreach (['paramCount','reset','execute','close'] as $m) try { $u->$m(); } catch (Throwable $e) { echo $m, ' ', $e->getMessage(), "\n"; }
