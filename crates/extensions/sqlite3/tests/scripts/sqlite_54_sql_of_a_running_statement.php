<?php
// getSQL() cannot bind values while the statement runs, and leaves it running.
$db = new SQLite3(':memory:');
foreach ([false, true] as $x) { @$db->enableExceptions($x);
$s = $db->prepare('SELECT :a UNION SELECT :b'); $s->bindValue(':a', 1); $s->bindValue(':b', 2);
$t = function ($l, $f) use ($db, $s) { try { echo $l, ' '; var_dump($f()); } catch (Exception $e) { echo get_class($e), $e->getCode(), $e->getMessage(), "\n"; } echo $db->lastErrorCode(), $db->lastErrorMsg(), json_encode($s->busy()), "\n"; };
$t('idle', fn() => $s->getSQL(true));
$r = $s->execute();
$t('executed', fn() => $s->getSQL(true));
$t('fetch', fn() => $r->fetchArray(SQLITE3_NUM));
$t('busy', fn() => $s->getSQL(true));
$t('busy2', fn() => $s->getSQL());
$t('fetch', fn() => $r->fetchArray(SQLITE3_NUM));
$t('last', fn() => $s->getSQL(true));
$t('fetch', fn() => $r->fetchArray(SQLITE3_NUM));
$t('done', fn() => $s->getSQL(true));
$r->reset(); $t('reset', fn() => $s->getSQL(true));
$r->fetchArray(); $t('exec busy', fn() => $s->execute() !== false);
$s = $db->prepare('SELECT 1 UNION SELECT 2'); $r = $s->execute(); $r->fetchArray();
$t('no params', fn() => $s->getSQL(true));
}
