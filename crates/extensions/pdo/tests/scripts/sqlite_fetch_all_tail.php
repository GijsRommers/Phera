<?php
$db = new PDO('sqlite::memory:');
$s = $db->prepare("SELECT 1 AS id, NULL AS label UNION ALL SELECT 2, X'6100FF' UNION ALL SELECT 3, ''");
foreach ([false, true] as $stringify) {
    $db->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, $stringify);
    foreach ([PDO::FETCH_ASSOC, PDO::FETCH_NUM, PDO::FETCH_BOTH, PDO::FETCH_OBJ] as $mode) {
        $s->execute();
        var_dump($s->fetch(PDO::FETCH_NUM));
        $tail = $s->fetchAll($mode);
        if ($mode === PDO::FETCH_OBJ) {
            $tail[0]->id = 42;
            $tail = array_map(fn($row) => (array) $row, $tail);
        } else {
            $tail[0][$mode === PDO::FETCH_NUM ? 0 : 'id'] = 42;
        }
        var_dump(bin2hex(serialize($tail)), $s->fetchAll($mode), $s->fetch());
    }
}
