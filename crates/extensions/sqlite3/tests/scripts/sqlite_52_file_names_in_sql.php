<?php
// Relative names in ATTACH follow chdir(), also in a URI.
$d = $argv[1]; mkdir("$d/sub"); chdir("$d/sub");
$clean = fn($t) => str_replace($d, '', $t);
$s3 = new SQLite3(':memory:'); $s3->enableExceptions(true);
$list = function () use ($s3, $clean) { $r = $s3->query('PRAGMA database_list'); while ($x = $r->fetchArray(SQLITE3_NUM)) echo $clean(implode('|', $x)), "\n"; };
$s3->exec("ATTACH 's.db' AS o; CREATE TABLE IF NOT EXISTS o.t(x)");
$s3->query("ATTACH 'second.db' AS u; CREATE TABLE IF NOT EXISTS u.t(x)");
$q = $s3->prepare('ATTACH ?1 AS w'); $q->bindValue(1, 'w.db'); $q->execute(); var_dump($q->getSQL(), $q->getSQL(true));
$q = $s3->prepare('ATTACH "w.db" AS w2; SELECT 1'); var_dump($q->getSQL(), $q->getSQL(true));
$list();
foreach (['query', 'querySingle', 'exec'] as $m) try { $x = $s3->$m("ATTACH 'nodir/s.db' AS z"); } catch (Exception $e) { echo $clean($e->getMessage()), "\n"; }
$u = new SQLite3('u.db', SQLITE3_OPEN_READWRITE | SQLITE3_OPEN_CREATE | 0x40);
$u->exec("ATTACH 'file:uri.db' AS o; CREATE TABLE o.t(x); VACUUM INTO 'copy.db'");
print_r(array_diff(scandir('.'), ['.', '..']));
