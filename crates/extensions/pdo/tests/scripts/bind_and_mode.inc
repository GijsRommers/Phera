<?php
// bindValue() and setFetchMode() as a framework calls them for every query, and fetchAll() of objects.
$try = function (string $what, callable $call) {
    try { $result = json_encode($call(), JSON_PARTIAL_OUTPUT_ON_ERROR); }
    catch (Throwable $e) { $result = get_class($e) . ': ' . $e->getMessage() . ' @' . $e->getLine(); }
    echo $what, ': ', $result, "\n";
};
final class Select {
    public int $typed = 7; public ?string $none = null; public readonly string $fixed;
    public function __construct(public PDO $db) { $this->fixed = 'fixed'; }
    public function bind(PDOStatement $s, array $bindings): void {
        foreach ($bindings as $key => $value) {
            $s->bindValue(is_string($key) ? $key : $key + 1, $value, match (true) {
                is_int($value) => PDO::PARAM_INT, is_resource($value) => PDO::PARAM_LOB, default => PDO::PARAM_STR,
            });
        }
    }
    public function all(string $sql, array $bindings = []): array {
        $s = $this->db->prepare($sql);
        $s->setFetchMode(PDO::FETCH_OBJ);
        $this->bind($s, $bindings);
        $s->execute();
        return $s->fetchAll();
    }
}
$select = new Select($db);
$pair = "SELECT CAST(? AS $text) AS a, CAST(? AS $text) AS b";
$named = "SELECT CAST(:a AS $text) AS a, CAST(:b AS $text) AS b";
for ($i = 0; $i < 3; $i++) {
    var_dump($select->all($pair, [$i, "text $i"]), $select->all($named, ['a' => null, 'b' => $i]), $select->all($named, [':b' => 'second', ':a' => 'first']));
}
$db->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_EXCEPTION);
foreach ([[1], [1, 2, 3], ['a' => 1], [2 => 'late', 0 => 'early'], []] as $i => $wrong) $try("wrong $i", fn () => $select->all($pair, $wrong));
foreach ([['a' => 1], ['a' => 1, 'c' => 2], [1, 2], ['a' => 1, 'b' => 2, ':a' => 3]] as $i => $wrong) $try("wrong name $i", fn () => $select->all($named, $wrong));

// Every kind of value with every type; the caller keeps its own.
$s = $db->prepare($pair);
$bind = function ($value, ...$type) use ($s) { $before = $value; $done = $s->bindValue(1, $value, ...$type); return [$done, $value === $before]; };
class Words { public function __toString(): string { echo '[words]'; return 'words'; } }
$n = 5; $alias = &$n;
foreach ([0, -12, PHP_INT_MIN, PHP_INT_MAX, 1.5, -0.0, 1e100, true, false, null, '', '0', "a\u{e9}", ' 12 ', $alias, new Words] as $i => $value) {
    foreach ([[], [PDO::PARAM_STR], [PDO::PARAM_INT], [PDO::PARAM_BOOL], [PDO::PARAM_NULL]] as $j => $type) {
        $try("value $i $j", function () use ($bind, $value, $type, $s) {
            $s->bindValue(2, $type[0] ?? 'none');
            $kept = $bind($value, ...$type); $s->execute(); return [$kept, $s->fetchAll(PDO::FETCH_NUM)];
        });
    }
}
$try('reference', function () use ($s, &$n) { $s->bindValue(1, $n); $s->bindValue(2, $n, PDO::PARAM_INT); $n = 6; $s->execute(); return [$n, $s->fetchAll(PDO::FETCH_NUM)]; });
$try('same twice', function () use ($s) { $x = 1; $s->bindValue($x, $x); $s->bindValue(2, $x, $x); $s->execute(); return [$x, $s->fetchAll(PDO::FETCH_NUM)]; });
$try('properties', function () use ($s, $select) { $s->bindValue(1, $select->typed); $s->bindValue(2, $select->fixed); $s->execute(); return [$select->typed, $s->fetchAll(PDO::FETCH_NUM)]; });
$try('replaced', function () use ($s) { $s->bindValue(1, 'old'); $s->bindValue(2, 'kept'); $s->bindValue(1, 'new'); $s->execute(); return $s->fetchAll(PDO::FETCH_NUM); });
$try('after execute([])', function () use ($s) { $s->execute(['x', 'y']); $s->fetchAll(); $s->bindValue(2, 'z'); $s->execute(); return $s->fetchAll(PDO::FETCH_NUM); });
$try('bindParam and then bindValue', function () use ($s) { $v = 'one'; $s->bindParam(1, $v); $s->bindValue(2, 2); $v = 'changed'; $s->execute(); $r = $s->fetchAll(PDO::FETCH_NUM); $s->bindValue(1, 'free'); $v = 'again'; $s->execute(); return [$r, $s->fetchAll(PDO::FETCH_NUM), $v]; });
$many = $db->prepare('SELECT ' . implode(', ', array_map(fn ($i) => "CAST(? AS $text) AS c$i", range(1, 40))));
$try('backwards', function () use ($many) { for ($i = 40; $i > 0; $i--) $many->bindValue($i, "v$i"); $many->execute(); return $many->fetchAll(PDO::FETCH_NUM); });
$calls = [
    fn () => $s->bindValue('1', 'a'), fn () => $s->bindValue(1.0, 'a'), fn () => $s->bindValue(true, 'a'), fn () => $s->bindValue(null, 'a'), fn () => $s->bindValue([], 'a'),
    fn () => $s->bindValue(0, 'a'), fn () => $s->bindValue(-1, 'a'), fn () => $s->bindValue('', 'a'), fn () => $s->bindValue(PHP_INT_MIN, 'a'),
    fn () => $s->bindValue(1), fn () => $s->bindValue(), fn () => $s->bindValue(1, 2, 3, 4), fn () => $s->bindValue(1, 'a', '1'), fn () => $s->bindValue(1, 'a', null), fn () => $s->bindValue(1, 'a', 'x'),
    fn () => $s->bindValue(value: 'a', param: 1), fn () => $s->bindValue(...[1, 'spread']), fn () => call_user_func([$s, 'bindValue'], 1, 'called'), fn () => ($s->bindValue(...))(1, 'closure'), fn () => $s->bindValue(1, $undefined),
];
foreach ($calls as $i => $call) for ($again = 0; $again < 2; $again++) $try("bindValue $i", $call);

// The mode stays with the statement until another one comes.
$s = $db->prepare("SELECT 1 AS id, 'x' AS name UNION ALL SELECT 2, 'y' ORDER BY 1"); $two = $db->prepare("SELECT 1 AS id, 'x' AS name UNION ALL SELECT 2, 'y' ORDER BY 1");
$set = fn ($statement, $mode) => $statement->setFetchMode($mode);
foreach ([PDO::FETCH_OBJ, PDO::FETCH_NUM, PDO::FETCH_ASSOC, PDO::FETCH_BOTH, PDO::FETCH_NAMED, PDO::FETCH_KEY_PAIR, PDO::FETCH_DEFAULT, PDO::FETCH_OBJ, PDO::FETCH_GROUP, PDO::FETCH_UNIQUE | PDO::FETCH_NUM, PDO::FETCH_NUM, PDO::FETCH_COLUMN, PDO::FETCH_CLASS, -1, 99, 1 << 30, '5', '3', 5.0, 5.5, null, 'x', []] as $i => $mode) {
    $try("mode $i", fn () => $set($s, $mode));
    // PHP's fetch() has no case for FETCH_KEY_PAIR as the mode of the statement: it crashes on Linux.
    $try("fetch $i", function () use ($s, $mode) { $s->execute(); $one = $mode === PDO::FETCH_KEY_PAIR ? 'left out' : $s->fetch(); $one = is_object($one) ? get_object_vars($one) : $one; $s->closeCursor(); $s->execute(); return [$one, $s->fetchAll()]; });
    $set($two, PDO::FETCH_NUM); $two->execute(); echo json_encode($two->fetchAll()), "\n";
}
$calls = [
    fn () => $s->setFetchMode(), fn () => $s->setFetchMode(PDO::FETCH_OBJ, 1), fn () => $s->setFetchMode(PDO::FETCH_COLUMN, 1), fn () => $s->setFetchMode(PDO::FETCH_COLUMN, 'x'), fn () => $s->setFetchMode(mode: PDO::FETCH_NUM),
    fn () => $s->setFetchMode(...[PDO::FETCH_ASSOC]), fn () => $s->setFetchMode(...[PDO::FETCH_COLUMN, 1]), fn () => call_user_func([$s, 'setFetchMode'], PDO::FETCH_OBJ), fn () => call_user_func_array([$s, 'setFetchMode'], [PDO::FETCH_COLUMN, 0]),
    fn () => ($s->setFetchMode(...))(PDO::FETCH_NUM), fn () => $s->setFetchMode(PDO::FETCH_CLASS, Row::class), fn () => $s->setFetchMode(PDO::FETCH_CLASS, 'Nothing'), fn () => $s->setFetchMode(PDO::FETCH_CLASS | PDO::FETCH_PROPS_LATE, Row::class, ['late']), fn () => $s->setFetchMode(PDO::FETCH_NUM),
];
class Row { public $id; public function __construct(public $made = 'plain') {} }
foreach ($calls as $i => $call) for ($again = 0; $again < 2; $again++) { $try("setFetchMode $i", $call); $try('then', function () use ($s) { $s->execute(); return [$s->fetchAll(), ($s->execute() ? $s->fetchAll(PDO::FETCH_COLUMN) : null)]; }); }
class Loud extends PDOStatement {
    public function setFetchMode($mode, ...$args): true { echo '[mode ', $mode, ' ', count($args), '] '; return parent::setFetchMode($mode, ...$args); }
    public function bindValue(string|int $param, mixed $value, int $type = PDO::PARAM_STR): bool { echo "[bind $param] "; return parent::bindValue($param, $value, $type); }
}
$db->setAttribute(PDO::ATTR_STATEMENT_CLASS, [Loud::class]);
$try('own class', fn () => $select->all($pair, [1, 'loud'])); $db->setAttribute(PDO::ATTR_STATEMENT_CLASS, [PDOStatement::class]);

// Without a mode it is that of the connection at that moment.
$sql = "SELECT 1 AS id, 'x' AS name UNION ALL SELECT 2, 'y' ORDER BY 1"; $early = $db->prepare($sql); $early->setFetchMode(PDO::FETCH_DEFAULT);
foreach ([PDO::FETCH_ASSOC, PDO::FETCH_NUM, PDO::FETCH_OBJ, PDO::FETCH_GROUP | PDO::FETCH_NUM, PDO::FETCH_BOTH] as $default) {
    $db->setAttribute(PDO::ATTR_DEFAULT_FETCH_MODE, $default);
    foreach ([PDO::FETCH_NUM, PDO::FETCH_KEY_PAIR, PDO::FETCH_UNIQUE | PDO::FETCH_ASSOC] as $before) foreach ([PDO::FETCH_DEFAULT, PDO::FETCH_GROUP, PDO::FETCH_UNIQUE] as $mode) {
        $s = $db->prepare($sql); $s->setFetchMode($before); $s->setFetchMode($mode); $s->execute(); $one = $s->fetch(); $s->closeCursor(); $s->execute();
        $try("default $default $before $mode", fn () => [$one, $s->fetchAll(), $db->query($sql, $mode)->fetchAll()]);
    }
    $early->execute(); echo json_encode($early->fetchAll()), "\n";
}

// Objects of a whole result: their numbers, lifetimes and properties.
$rows = fn (int $count) => 'SELECT * FROM (' . implode(' UNION ALL ', array_map(fn ($i) => "SELECT $i AS id, 'name $i' AS name, NULL AS blank", range(1, $count))) . ') r ORDER BY 1';
$base = spl_object_id(new stdClass);
$all = $select->all($rows(4)); var_dump($all); echo implode(' ', array_map(fn ($o) => spl_object_id($o) - $base, $all)), ' ', get_class($all[0]), "\n";
$weak = WeakReference::create($all[1]); $map = new WeakMap; $map[$all[2]] = 'kept'; unset($all[1]); var_dump($weak->get(), count($map)); $all = null; var_dump(count($map));
$all = $select->all($rows(300)); $all[0]->self = $all[0]; $all[5]->name = 'changed'; $all[6]->{'0'} = 'zero'; unset($all[7]->id, $all[7]->name, $all[7]->blank);
$copy = clone $all[5]; $copy->name = 'copy'; $ref = &$all[8]->id; $ref = 'through'; unset($ref);
echo json_encode(array_slice($all, 1, 9)), "\n"; var_dump($all[0], $copy, $all[9] == $all[10], isset($all[9]->blank), property_exists($all[9], 'blank'), $all[299]->id, count(array_unique(array_map('spl_object_id', $all))));
// From here on the numbers of the objects depend on the garbage collector.
$show = function (array $rows) { foreach ($rows as $row) { echo get_class($row), ' '; var_dump(get_object_vars($row)); } };
for ($i = 0, $sum = 0; $i < 60; $i++) foreach ($select->all($rows(300)) as $row) { $row->self = $row; $sum += $row->id; }
var_dump($sum, gc_collect_cycles() > 0, count($select->all("SELECT 1 AS a FROM (SELECT 1 AS b) r WHERE 1 = 0")));
foreach ([PDO::NULL_TO_STRING, PDO::NULL_NATURAL] as $nulls) foreach ([true, false] as $strings) foreach ([PDO::CASE_UPPER, PDO::CASE_NATURAL] as $case) {
    $db->setAttribute(PDO::ATTR_ORACLE_NULLS, $nulls); $db->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, $strings); $db->setAttribute(PDO::ATTR_CASE, $case);
    $show($select->all($rows(2)));
}
$show($select->all('SELECT 1 AS a, 2 AS b, 3 AS a')); $show($select->all('SELECT 1 AS a, 2 AS b, 3 AS a UNION ALL SELECT 4, 5, 6 ORDER BY 1'));
$s = $db->prepare($rows(5)); $s->setFetchMode(PDO::FETCH_OBJ); $s->execute(); $show([$s->fetch()]); var_dump($s->fetch()->id, count($s->fetchAll()), $s->fetchAll(), $s->fetch());
$s->execute(); foreach ($s as $key => $row) echo $key, get_class($row), $row->name, ' '; echo "\n";
$s->execute(); echo json_encode([$s->fetchAll(PDO::FETCH_GROUP), $s->execute(), $s->fetchAll(PDO::FETCH_UNIQUE | PDO::FETCH_OBJ)]), "\n";
