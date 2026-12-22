<?php
$dsn = 'sqlite:' . $argv[1] . '/schema.db';
$db = new PDO($dsn);
$db->exec('CREATE TABLE t(x INT); INSERT INTO t VALUES (7)');
$other = new PDO($dsn);
$s = $db->prepare('SELECT * FROM t WHERE x = :id');
$s->bindParam(':id', $id, PDO::PARAM_INT);
foreach ([7, 7, 0, 7] as $i => $id) {
    if ($i === 1) $other->exec("ALTER TABLE t ADD COLUMN y TEXT DEFAULT 'ok'");
    if ($i === 2) $other->exec("ALTER TABLE t ADD COLUMN z REAL DEFAULT 2.5");
    if ($i === 3) $other->exec('ALTER TABLE t RENAME COLUMN y TO label');
    $s->execute();
    var_dump($s->columnCount(), $s->fetchAll(PDO::FETCH_ASSOC));
    if ($i) var_dump($s->getColumnMeta(1)['name'] ?? null);
    $s->closeCursor();
}
