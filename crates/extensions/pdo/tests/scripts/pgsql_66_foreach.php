<?php
// `foreach ($db->query('SELECT 1') as $row)` reads the rows that are left.
$db = new PDO('pgsql:host=127.0.0.1;port=54329;dbname=phera_test', 'phera', 'phera');
class Row { public $a; public function __construct(public $tag = 'none') {} }
class Reversed extends PDOStatement {
    public function getIterator(): Iterator { return new ArrayIterator(array_reverse($this->fetchAll(PDO::FETCH_NUM))); }
}
$sql = 'SELECT 1 AS a UNION ALL SELECT 2 UNION ALL SELECT 3';
$show = function ($rows) { foreach ($rows as $k => $row) echo json_encode($k), ' ', json_encode($row), "\n"; echo "--\n"; };
$try = function (callable $f) { try { $f(); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; } };

$show($db->query($sql));
foreach ($db->query($sql, PDO::FETCH_NUM) as [$a]) echo $a, "\n";
foreach ([PDO::FETCH_ASSOC, PDO::FETCH_OBJ, PDO::FETCH_NAMED] as $mode) $show($db->query($sql, $mode));
$show($db->query($sql, PDO::FETCH_COLUMN, 0));
$show($db->query('SELECT 1 = 2 AS f UNION ALL SELECT NULL UNION ALL SELECT 1 = 1', PDO::FETCH_COLUMN, 0));
foreach ($db->query($sql, PDO::FETCH_CLASS, Row::class, ['made']) as $row) echo get_class($row), json_encode($row), "\n";

// a statement goes on where the last read ended
$s = $db->prepare($sql); $try(fn () => $show($s)); $s->execute();
foreach ($s as $k => $row) { echo $k, $row['a'], "\n"; break; }
echo $s->fetchColumn(), "\n"; $show($s); $show($s); $s->execute(); $show($s);
$s->execute(); foreach ($s as $row) { echo 'outer', $row['a']; foreach ($s as $inner) echo ' inner', $inner['a']; echo "\n"; }
foreach ($s as $row) echo "never\n";

$s->execute(); $i = $s->getIterator(); echo get_class($i), ' ', $s->fetchColumn(), "\n";
var_dump($i->key(), $i->valid(), $i->current()['a']); $i->rewind(); $i->next(); var_dump($i->key(), $i->current()['a']);
$try(fn () => $i->rewind()); $i->next(); var_dump($i->valid(), $i->key(), $i->current());
$s->execute(); echo json_encode(iterator_to_array($s)), "\n"; $s->execute(); echo iterator_count($s), "\n";
$s->execute(); echo json_encode([...$s]), "\n";
$s->execute(); $g = (function () use ($s) { yield from $s; })(); foreach ($g as $k => $row) echo $k, $row['a'], "\n";
$s->execute(); $try(function () use ($s) { foreach ($s as &$row) echo "reference\n"; });
var_dump($s instanceof Traversable, $s instanceof IteratorAggregate, is_iterable($s));
$try(function () { foreach ((new ReflectionClass('PDOStatement'))->newInstanceWithoutConstructor() as $row) echo "never\n"; });

$db->setAttribute(PDO::ATTR_STATEMENT_CLASS, [Reversed::class]);
$s = $db->query($sql); echo get_class($s), "\n"; $show($s);

// a statement that failed, or never ran, reports that again
$db->setAttribute(PDO::ATTR_STATEMENT_CLASS, [PDOStatement::class]);
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });
$db->exec('CREATE TEMPORARY TABLE foreach_probe (a INT PRIMARY KEY)');
$db->exec('INSERT INTO foreach_probe VALUES (1)');
foreach ([PDO::ERRMODE_EXCEPTION, PDO::ERRMODE_WARNING, PDO::ERRMODE_SILENT] as $mode) {
    $db->setAttribute(PDO::ATTR_ERRMODE, $mode);
    $s = $db->prepare('SELECT 1');
    $try(function () use ($s, $show) { $show($s); });
    $try(function () use ($s) { foreach ($s as $row) echo "never\n"; });
    $s = $db->prepare('INSERT INTO foreach_probe VALUES (1)');
    $try(fn () => $s->execute());
    $try(function () use ($s, $show) { $show($s); });
    $try(function () use ($s) { $i = $s->getIterator(); var_dump($i->valid()); $i->next(); });
    if ($mode === PDO::ERRMODE_EXCEPTION) $db->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_WARNING);
}
