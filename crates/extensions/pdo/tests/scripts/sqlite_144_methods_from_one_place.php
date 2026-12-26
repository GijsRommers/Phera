<?php
// One place in the code that calls a method again and again: finished at once,
// waiting for a thread, refused, failing, with a warning.
require __DIR__ . '/sqlite_helpers.inc';
function rows(PDOStatement $s, ...$mode) { $all = []; while ($row = $s->fetch(...$mode)) $all[] = $row; return $all; }
function next_row($s, $mode) { return $s->fetch($mode); }
class Loud extends PDOStatement {
    public function fetch(int $mode = PDO::FETCH_DEFAULT, int $orientation = PDO::FETCH_ORI_NEXT, int $offset = 0): mixed {
        echo "[fetch] "; return parent::fetch($mode, $orientation, $offset);
    }
}
class Quiet extends PDOStatement { public $seen = 0; }
$p = db();
$p->exec('CREATE TABLE t (id INTEGER PRIMARY KEY, name TEXT, n REAL)');
$add = $p->prepare('INSERT INTO t VALUES (?, ?, ?)');
foreach ([[1, 'one', 1.5], [2, "t\0wo", null], [3, 'three', -0.0], [4, '', 1e20]] as $row) var_dump($add->execute($row));
$s = $p->prepare('SELECT * FROM t ORDER BY id');

// Every fetch mode from one call site.
foreach ([PDO::FETCH_ASSOC, PDO::FETCH_NUM, PDO::FETCH_BOTH, PDO::FETCH_OBJ, PDO::FETCH_NAMED, PDO::FETCH_DEFAULT] as $mode) {
    $s->execute();
    while ($row = next_row($s, $mode)) echo json_encode($row), "\n";
    var_dump(next_row($s, $mode));
}
// One call site, receivers of three classes.
foreach ([PDOStatement::class, Loud::class, Quiet::class, PDOStatement::class] as $class) {
    $p->setAttribute(PDO::ATTR_STATEMENT_CLASS, [$class]);
    $q = $p->query('SELECT id FROM t WHERE id < 3');
    while ($row = next_row($q, PDO::FETCH_NUM)) echo get_class($q), $row[0], "\n";
}
// Values of every kind to one bindValue, by value and through a reference.
$echo = $p->prepare('SELECT ?, typeof(?1)');
class Text { public function __construct(public $t) {} public function __toString(): string { echo "[text] "; return $this->t; } }
$n = 5; $ref = &$n;
$values = [1, 1.5, 'a', null, true, false, new Text('obj'), $ref, "\0\xff", PHP_INT_MIN];
foreach ($values as $i => $value) {
    foreach ([PDO::PARAM_STR, PDO::PARAM_INT, PDO::PARAM_NULL, PDO::PARAM_BOOL, PDO::PARAM_LOB] as $type) {
        try { var_dump($echo->bindValue(1, $value, $type)); $echo->execute(); $r = $echo->fetch(PDO::FETCH_NUM); echo bin2hex((string) $r[0]), ' ', $r[1], "\n"; }
        catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
    }
}
// Arguments that have to be converted, are missing or are too many.
$bad = [fn() => $s->fetch('2'), fn() => $s->fetch(null), fn() => $s->fetch('x'), fn() => $s->fetch([]), fn() => $s->fetch(2, 0, 0, 0),
    fn() => $echo->bindValue(1), fn() => $echo->bindValue(0, 1), fn() => $echo->bindValue('', 1), fn() => $echo->bindValue(1.7, 1), fn() => $echo->bindValue(1, $undefined),
    fn() => $s->fetchColumn(-1), fn() => $s->fetchColumn(9), fn() => $s->fetchAll(PDO::FETCH_COLUMN, 1), fn() => $s->fetchAll(),
    fn() => $echo->execute([1, 2, 3]), fn() => $echo->execute(['x' => 1]), fn() => $echo->execute('no'), fn() => $s->closeCursor(1), fn() => $s->nope()];
foreach ($bad as $i => $call) for ($again = 0; $again < 2; $again++) {
    $s->execute();
    try { echo $i, ' ', json_encode($call()), "\n"; } catch (Throwable $e) { echo $i, ' ', get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; }
}
// Errors: the place, the trace and the handler, in each error mode.
set_error_handler(function ($no, $text, $file, $line) { echo "handler $no: $text @$line "; foreach (debug_backtrace() as $f) echo ($f['class'] ?? '') . ($f['type'] ?? '') . $f['function'] . '(' . count($f['args'] ?? []) . ')@' . ($f['line'] ?? '-') . ' '; echo "\n"; return true; });
$p->exec('CREATE UNIQUE INDEX u ON t (name)');
foreach ([PDO::ERRMODE_SILENT, PDO::ERRMODE_WARNING, PDO::ERRMODE_EXCEPTION] as $mode) {
    $p->setAttribute(PDO::ATTR_ERRMODE, $mode);
    for ($i = 0; $i < 3; $i++) {
        try { var_dump($add->execute([10 + $i, 'one', 1])); }
        catch (PDOException $e) { echo $e->getMessage(), ' @', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
        echo json_encode($add->errorInfo()), $add->errorCode(), "\n";
        try { var_dump($p->query('SELECT nope')); } catch (PDOException $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
        try { var_dump($p->exec('NOPE')); } catch (PDOException $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
    }
}
// The last holder of a statement is the call itself, and results that are not used.
for ($i = 0; $i < 3; $i++) { var_dump($p->query("SELECT $i")->fetchColumn()); $p->query('SELECT 1'); $p->prepare('SELECT 2')->execute(); }
// The result goes where the receiver was; the receiver is also an argument.
for ($i = 0; $i < 2; $i++) { $x = $p->query('SELECT 7, 8'); $x = $x->fetch(PDO::FETCH_NUM); echo json_encode($x), "\n"; }
// A query that takes too long to finish at once.
for ($i = 0; $i < 3; $i++) { $long = $p->query('WITH RECURSIVE c(x) AS (SELECT 1 UNION ALL SELECT x + 1 FROM c WHERE x < 300000) SELECT sum(x) FROM c'); var_dump($long->fetchColumn(), $long->fetch(), $long->closeCursor()); }
// Transactions from one call site.
for ($i = 0; $i < 3; $i++) { var_dump($p->beginTransaction(), $p->inTransaction()); $add->execute([20 + $i, "n$i", $i]); var_dump($p->lastInsertId(), $i % 2 ? $p->commit() : $p->rollBack()); }
try { $p->commit(); } catch (PDOException $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
var_dump($p->query('SELECT count(*) FROM t')->fetchColumn());
