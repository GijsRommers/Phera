<?php
class WorkerRow {
    public $id;
    public $label;
}

$db = new PDO('sqlite::memory:');
$s = $db->prepare("SELECT CAST(:id AS INTEGER) AS id, :label AS label UNION ALL SELECT 2, NULL");
foreach ([PDO::FETCH_ASSOC, PDO::FETCH_NUM, PDO::FETCH_BOTH, PDO::FETCH_OBJ,
          PDO::FETCH_CLASS, PDO::FETCH_COLUMN, PDO::FETCH_KEY_PAIR] as $mode) {
    $s->execute(['id' => 1, ':label' => "a\0b"]);
    $rows = $mode === PDO::FETCH_CLASS ? $s->fetchAll($mode, WorkerRow::class) : $s->fetchAll($mode);
    var_dump($rows);
}
$s = $db->prepare('SELECT CAST(? AS INTEGER) AS id, ? AS label');
$payload = str_repeat("x", 4096);
for ($i = 0; $i < 10000; ++$i) {
    $label = $i % 2 ? null : $payload;
    $s->execute([$i, $label]);
    if ($s->fetch(PDO::FETCH_ASSOC) !== ['id' => $i, 'label' => $label]) {
        throw new Exception("Stale row at $i");
    }
    if ($i === 999) {
        $warm = memory_get_usage();
    }
}
var_dump(memory_get_usage() - $warm < 8 * 1024 * 1024);
