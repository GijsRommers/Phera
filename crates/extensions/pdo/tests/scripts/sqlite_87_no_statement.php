<?php
// SQL without a statement is prepared, and does nothing.
$db = new PDO('sqlite::memory:');
foreach (['-- only', ';', ' ', ' ; /* x */ ;'] as $sql) {
    echo json_encode($sql), "\n";
    foreach ([PDO::ERRMODE_EXCEPTION, PDO::ERRMODE_WARNING] as $mode) {
    $db->setAttribute(PDO::ATTR_ERRMODE, $mode);
    var_dump($db->query($sql)); echo json_encode([$db->errorCode(), $db->errorInfo()]), "\n";
    var_dump($db->exec($sql));
    $s = $db->prepare($sql);
    var_dump($s->queryString, $s->execute()); echo json_encode([$s->errorCode(), $s->errorInfo(), $db->errorInfo()]), "\n";
    var_dump($s->columnCount(), $s->rowCount(), $s->fetch(), $s->fetchAll(), $s->fetchColumn(), $s->getColumnMeta(0), $s->closeCursor());
    try { var_dump($s->bindValue(1, 'x'));} catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; } echo json_encode([$s->errorCode(), $s->errorInfo(), $db->errorInfo()]), "\n";
    try { var_dump($s->execute(['x']));} catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; } echo json_encode([$s->errorCode(), $s->errorInfo()]), "\n";
    try { var_dump($s->execute([':n' => 'x']));} catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; } echo json_encode([$s->errorCode(), $s->errorInfo()]), "\n";
    try { var_dump($s->getAttribute(Pdo\Sqlite::ATTR_READONLY_STATEMENT));} catch (Throwable $e) { echo get_class($e), $e->getMessage(), "\n"; }
    }
}
