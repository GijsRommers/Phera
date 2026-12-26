<?php
// `foreach ($pdo->query('SELECT 1') as $row)`: who else reads the statement, or
// changes it, while the loop runs.
require __DIR__ . '/sqlite_helpers.inc';
$p = db();
fill($p, 6);
$all = 'SELECT id, a, b FROM t';
function show($rows) { foreach ($rows as $key => $row) echo json_encode($key), ' ', json_encode($row), "\n"; echo "--\n"; }
class Row { public $id; public function __construct(public $tag = 'none') { echo 'new '; } public function __destruct() { echo "gone $this->id\n"; } }

echo "== modes\n";
foreach ([PDO::FETCH_DEFAULT, PDO::FETCH_ASSOC, PDO::FETCH_NUM, PDO::FETCH_BOTH, PDO::FETCH_OBJ, PDO::FETCH_NAMED] as $mode) {
    show($p->query("$all WHERE id < 3", $mode));
    show($p->query('SELECT 1 AS a, 2 AS a, NULL AS "0", 4 AS "1", 5 AS "", 6 AS "7"', $mode));
    show($p->query('SELECT 1 WHERE 0', $mode));
}
show($p->query($all, PDO::FETCH_COLUMN, 1));
t(fn () => show($p->query($all, PDO::FETCH_COLUMN, 9)));
// Not PDO::FETCH_KEY_PAIR: PHP's own loop has no case for it (`do_fetch` in pdo_stmt.c),
// so what happens is up to the C compiler: PHP 8.5 for Linux crashes.
foreach ($p->query("$all WHERE id < 4", PDO::FETCH_CLASS, Row::class, ['made']) as $row) echo $row->id, $row->tag, "\n";
unset($row);

echo "== values\n";
foreach ([[PDO::ATTR_STRINGIFY_FETCHES => true], [PDO::ATTR_ORACLE_NULLS => PDO::NULL_EMPTY_STRING], [PDO::ATTR_ORACLE_NULLS => PDO::NULL_TO_STRING], [PDO::ATTR_CASE => PDO::CASE_UPPER], [PDO::ATTR_DEFAULT_FETCH_MODE => PDO::FETCH_NUM]] as $options) {
    $o = db($options);
    foreach ($o->query("SELECT 1 AS a, 1.0 AS b, NULL AS c, '' AS d, x'00ff' AS e, 'x' AS f UNION ALL SELECT -9223372036854775807 - 1, 1e300, 'é', 'y', NULL, 0.1") as $row) var_dump($row);
}
$s = $p->query($all);
foreach ($s as $row) { var_dump($row); $p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, $row['id'] % 2 === 1); if ($row['id'] == 4) break; }
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, false);

echo "== the loop's own row\n";
$kept = [];
foreach ($p->query($all, PDO::FETCH_ASSOC) as $key => $row) { $row['a'] .= '!'; $row[] = $key; $kept[] = $row; $key = 'changed'; }
echo json_encode($kept), "\n";
foreach ($p->query($all, PDO::FETCH_NUM) as [$id, , $b]) echo $id + $b, ' ';
foreach ($p->query($all, PDO::FETCH_ASSOC) as ['id' => $id, 'a' => $a]) echo $id, $a, ' ';
$target = []; $o = new stdClass;
foreach ($p->query($all, PDO::FETCH_NUM) as $target[]);
foreach ($p->query($all, PDO::FETCH_NUM) as $o->key => $o->row) echo $o->key, $o->row[0], ' ';
echo json_encode($target), "\n";
$r = &$alias;
foreach ($p->query($all, PDO::FETCH_NUM) as $k => $r) { echo $k, $alias[0], ' '; if ($k == 2) { unset($r); } }
echo json_encode([$alias, $r]), "\n";
t(function () use ($p, $all) { foreach ($p->query($all) as &$row) echo "reference\n"; });

echo "== other readers\n";
$s = $p->prepare($all);
t(function () use ($s) { foreach ($s as $row) echo "never\n"; });
$s->execute();
foreach ($s as $k => $row) { echo $k, ':', $row['id'], ' ', $s->fetchColumn() ?: 'none', "\n"; }
$s->execute();
foreach ($s as $row) { echo 'outer', $row['id']; foreach ($s as $k => $inner) { echo " $k:", $inner['id']; if ($k === 1) break; } echo "\n"; }
$s->execute();
foreach ($s as $k => $row) { echo $k, $row['id'], ' '; if ($k === 1) echo count($s->fetchAll()), ' '; }
echo "\n";
$s->execute(); $n = 0;
foreach ($s as $k => $row) { echo $k, $row['id'], ' '; if ($n++ < 2) $s->execute(); if ($n === 5) $s->closeCursor(); }
echo "\n";
$s->execute();
foreach ($s as $k => $row) { echo $k, json_encode($row), ' '; $s->setFetchMode(...[[PDO::FETCH_NUM], [PDO::FETCH_COLUMN, 1], [PDO::FETCH_OBJ], [PDO::FETCH_CLASS, Row::class], [PDO::FETCH_ASSOC], [PDO::FETCH_NUM]][$k]); }
unset($row);
echo "\n";
$s->setFetchMode(PDO::FETCH_NUM); $s->execute();
foreach ($s as $k => $row) { echo $k, $row[0], ' '; if ($k === 2) break; }
foreach ($s as $k => $row) { echo $k, $row[0], ' '; if ($k === 0) continue; $k = 10; }
foreach ($s as $row) echo 'never';
echo json_encode($row), "\n";
$s->execute();
foreach ($s as $row) { $row = null; unset($s); echo 'on '; }
$pdo = db(); $s = $pdo->query('SELECT 1 UNION ALL SELECT 2 UNION ALL SELECT 3');
foreach ($s as $row) { $s = $pdo = null; echo $row[0], ' '; }
echo "\n";

echo "== all the ways\n";
$new = fn () => $p->query($all, PDO::FETCH_NUM);
$i = $new()->getIterator();
foreach ($i as $k => $row) { echo $k, $row[0], json_encode($i->current()), $i->key(), ' '; }
$i = $new()->getIterator(); $i->next();
t(function () use ($i) { foreach ($i as $row) echo "never\n"; });
foreach (new IteratorIterator($new()) as $k => $row) echo $k, $row[0], ' ';
foreach (new NoRewindIterator(new IteratorIterator($new())) as $k => $row) echo $k, $row[0], ' ';
foreach (new LimitIterator(new IteratorIterator($new()), 1, 2) as $k => $row) echo $k, $row[0], ' ';
foreach ((function () use ($new) { yield 0 => ['first']; yield from $new(); return 1; })() as $k => $row) echo $k, $row[0], ' ';
foreach ((function () use ($new) { foreach ($new() as $k => $row) { $got = yield $k => $row; } })() as $k => $row) echo $k, $row[0], ' ';
echo json_encode([...$new()]), json_encode(iterator_to_array($new(), false)), iterator_count($new()), json_encode(array_map(fn ($r) => $r[0], iterator_to_array($new()))), "\n";
class Own extends PDOStatement { public $rows = 0; public function fetch(int $mode = 0, int $o = 0, int $n = 0): mixed { echo "own fetch\n"; return parent::fetch($mode, $o, $n); } }
class Around extends PDOStatement { public function getIterator(): Iterator { foreach (parent::getIterator() as $k => $row) yield "k$k" => $row; } }
foreach ([Own::class, Around::class] as $class) { $o = db([PDO::ATTR_STATEMENT_CLASS => [$class]]); show($o->query($all)); }
foreach ($new() as $row) { foreach ($new() as $inner) { if ($inner[0] > $row[0]) continue 2; if ($row[0] === 4) break 2; echo $row[0], $inner[0], ' '; } }
echo "\n";
function first($rows) { foreach ($rows as $row) return $row[0]; }
function thrown($rows) { try { foreach ($rows as $row) if ($row[0] === 3) throw new Exception("at $row[0]"); } catch (Exception $e) { return $e->getMessage() . first($rows); } finally { echo 'finally '; } }
echo first($new()), thrown($new()), "\n";

echo "== errors and writes\n";
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });
$half = "SELECT id, CASE id WHEN 3 THEN abs(-9223372036854775807 - 1) ELSE id END AS v FROM t";
foreach ([PDO::ERRMODE_EXCEPTION, PDO::ERRMODE_WARNING, PDO::ERRMODE_SILENT] as $mode) {
    $p->setAttribute(PDO::ATTR_ERRMODE, $mode);
    $s = $p->prepare($half);
    t(function () use ($s) { $s->execute(); foreach ($s as $k => $row) echo $k, $row['v'], ' '; return $s->errorInfo(); });
    echo json_encode($s->errorInfo()), "\n";
    $s = $p->query($all);
    t(function () use ($s) { foreach ($s as $k => $row) { echo $k, $row['id'], ' '; if ($k === 1) $s->fetchColumn(12); } });
    echo json_encode($s->errorInfo()), "\n";
}
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
foreach ($p->query($all, PDO::FETCH_NUM) as $k => $row) { if ($k < 3) $p->exec("INSERT INTO t(a) VALUES ('more $k')"); $p->exec("DELETE FROM t WHERE id = 5"); echo $row[0], ' '; }
$p->beginTransaction();
$add = $p->prepare('INSERT INTO t(a) VALUES (?)');
foreach ($p->query($all, PDO::FETCH_NUM) as $k => $row) { $add->execute([$row[1]]); if ($k > 12) break; echo $row[0], ' '; }
$p->rollBack();
echo $p->query('SELECT count(*) FROM t')->fetchColumn(), "\n";
$sum = 0;
foreach ($p->query('WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 20000) SELECT i, i * 0.5 AS half FROM n') as $k => $row) $sum += $k + $row['i'] + $row[1];
var_dump($sum);
