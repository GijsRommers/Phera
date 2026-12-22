<?php
// bindValue() without a type takes the value's own; bindParam() a text.
class S { function __toString() { return 'obj'; } }
enum E: string { case A = 'a'; }
$db = new SQLite3(':memory:'); $db->enableExceptions(true);
$s = $db->prepare('SELECT typeof(?1), ?1');
foreach ([5, 1.5, true, false, null, 'x', '7', $object = new S, [1], E::A, NAN, 1e20] as $v) {
  foreach (['bindValue', 'bindParam'] as $m) {
    foreach ([[], [SQLITE3_TEXT], [SQLITE3_INTEGER], [SQLITE3_FLOAT], [SQLITE3_BLOB], [SQLITE3_NULL]] as $t) {
      $s->clear(); $w = $v;
      try { $r = $s->$m(1, $w, ...$t); $x = $s->execute()->fetchArray(SQLITE3_NUM); echo $m, json_encode($t), ' ', json_encode($r), ' ', $x[0], ' '; var_dump($x[1], $w); }
      catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
    }
  }
}
$w = 1; $s->clear(); $s->bindParam(1, $w); $w = 'later'; var_dump($s->execute()->fetchArray(SQLITE3_NUM), $w);
$w = null; $s->clear(); $s->bindParam(1, $w); $w = 5; var_dump($s->execute()->fetchArray(SQLITE3_NUM), $w);
$s->clear(); $s->bindValue(param: 1, value: 5); var_dump($s->execute()->fetchArray(SQLITE3_NUM));
$s->clear(); $s->bindValue(1, 5, type: SQLITE3_TEXT); var_dump($s->execute()->fetchArray(SQLITE3_NUM));
