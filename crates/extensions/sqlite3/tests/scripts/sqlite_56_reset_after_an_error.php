<?php
// The first reset() after a failed step reports that step's error again.
function attempt(string $what, SQLite3 $db, callable $call): void
{
    try {
        $value = $call();
        echo $what, ': ', is_object($value) ? get_class($value) : var_export($value, true);
    } catch (Exception $e) {
        echo $what, ': ', get_class($e), ' ', $e->getCode(), ' ', $e->getMessage();
    }
    echo ' | ', $db->lastErrorCode(), ' ', $db->lastErrorMsg(), "\n";
}
set_error_handler(function ($level, $message) { echo "[$message] "; return true; });
foreach ([false, true] as $exceptions) {
    $db = new SQLite3(':memory:');
    $db->enableExceptions($exceptions);
    $db->exec('CREATE TABLE t(x UNIQUE); CREATE TABLE f(x); INSERT INTO t VALUES (1)');

    echo "constraint\n";
    $insert = $db->prepare('INSERT INTO t VALUES (?)');
    $insert->bindValue(1, 1);
    attempt('execute', $db, fn() => $insert->execute());
    attempt('sql', $db, fn() => $insert->getSQL(true));
    attempt('reset', $db, fn() => $insert->reset());
    attempt('reset', $db, fn() => $insert->reset());
    // Whether binding clears the error depends on the SQLite version.
    var_dump($insert->getSQL(true));
    attempt('execute', $db, fn() => $insert->execute());
    attempt('clear', $db, fn() => $insert->clear());
    $insert->bindValue(1, 2);
    attempt('execute', $db, fn() => $insert->execute());
    attempt('reset', $db, fn() => $insert->reset());

    echo "error\n";
    $create = $db->prepare('CREATE TABLE u(x)');
    $result = $create->execute();
    attempt('fetch', $db, fn() => $result->fetchArray());
    attempt('sql', $db, fn() => $create->getSQL(true));
    attempt('reset', $db, fn() => $result->reset());
    attempt('reset', $db, fn() => $result->reset());
    attempt('fetch', $db, fn() => $result->fetchArray());
    attempt('reset', $db, fn() => $create->reset());
    attempt('execute', $db, fn() => $create->execute());
    attempt('reset', $db, fn() => $create->reset());
    attempt('fetch', $db, fn() => $result->fetchArray());
    attempt('finalize', $db, fn() => $result->finalize());
    attempt('reset', $db, fn() => $create->reset());
    attempt('close', $db, fn() => $create->close());

    echo "later row\n";
    $rows = $db->query("SELECT json(v) FROM (SELECT '1' v UNION ALL SELECT 'x')");
    attempt('fetch', $db, fn() => $rows->fetchArray(SQLITE3_NUM)[0]);
    attempt('fetch', $db, fn() => $rows->fetchArray(SQLITE3_NUM));
    attempt('reset', $db, fn() => $rows->reset());
    var_dump($rows->fetchArray(SQLITE3_NUM)[0]);
    attempt('reset', $db, fn() => $rows->reset());
    $rows->fetchArray();
    attempt('fetch', $db, fn() => $rows->fetchArray(SQLITE3_NUM));
    var_dump($rows->fetchArray(SQLITE3_NUM)[0]);
}
