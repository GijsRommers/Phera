<?php
// `fetchObject()` in loops: each call site fetches into several classes, and
// all but the first call go through what the first one remembered.
namespace Shop {
    class Item { public $id; public $name; }
}
namespace {
    #[AllowDynamicProperties] class Loose {}
    class Bare {}
    class Typed { public int $id; public ?string $name = 'default'; protected float $price = 0.5; private $n = 'own'; }
    class Heir extends Typed { private $n = 'heir'; public $extra = [1]; }
    class Wrong { public $id; public array $name; }
    class Fixed { public readonly int $id; public $name; }
    class Asym { public private(set) int $id; public protected(set) string $name = ''; }
    class Counted { public static $made = 0; public $id; public function __construct(public $more = 'none') { self::$made++; } }
    class Kid extends Counted {}
    class Hidden { public $id; private function __construct(public $more = 0) {} }
    class Gone { public $id; public $name; public function __destruct() { echo "gone $this->id\n"; } }
    class Magic { public $data = []; public function __set($k, $v) { $this->data[$k] = $v; } }
    class Copies { public $id; public function __clone() { echo "clone\n"; } public function __get($k) { return "get $k"; } }
    abstract class Shape { public $id; }
    interface Marker {}
    trait Part {}
    enum Suit { case Heart; }
    class_alias('Shop\Item', 'Other');
    spl_autoload_register(function ($class) {
        echo "load $class\n";
        if ($class === 'Loaded') { eval('class Loaded { public $id; public $name; }'); }
    });
    function trace() {
        foreach (array_slice(debug_backtrace(), 1) as $frame) {
            echo '  ', $frame['class'] ?? '', $frame['type'] ?? '', $frame['function'], ' ', $frame['line'] ?? '-';
        }
        echo "\n";
    }
    set_error_handler(function ($no, $text) { echo "[$text]"; trace(); return true; });

    $db = new PDO('sqlite::memory:');
    $db->exec('CREATE TABLE t (id INTEGER, name TEXT, price REAL, n)');
    $db->exec("INSERT INTO t VALUES (1, 'one', 1.5, NULL), (2, 'two', 2, 'x'), (3, NULL, -0.25, 3)");
    $columns = ['*', 'id, name', 'name, id', 'id, id, name', "id, name AS 'a b', price AS '7'", 'n AS id, n AS name'];
    $classes = [null, 'stdClass', 'STDCLASS', '\stdClass', 'Shop\Item', '\shop\ITEM', 'Other', 'Loose', 'Bare', 'Typed', 'Heir',
        'Wrong', 'Fixed', 'Asym', 'Counted', 'Gone', 'Magic', 'Copies', 'Loaded', 'ArrayObject', 'Exception', 'Missing', 'Shape',
        'Marker', 'Part', 'Suit', '', "a\0b", 'stdClass'];
    function show($object) {
        if (!is_object($object)) { var_dump($object); return; }
        echo get_class($object), ' ', $object instanceof Exception ? 'exception' : json_encode((array) $object), "\n";
    }
    foreach ($columns as $list) {
        foreach ($classes as $class) {
            echo "== $list, ", json_encode($class), "\n";
            $statement = $db->query("SELECT $list FROM t ORDER BY rowid");
            for ($i = 0; $i < 5; $i++) {
                try { $object = $statement->fetchObject($class); show($object); }
                catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
            }
            unset($object, $e);
        }
    }

    echo "== arguments, and classes that make no object\n";
    $classes = ['stdClass', 'Bare', 'Counted', 'Kid', 'Hidden', 'ArrayObject', 'Shape', 'Marker', 'Part', 'Suit'];
    foreach (['SELECT 1 AS id UNION SELECT 2', 'SELECT 1 AS id WHERE 0'] as $sql) {
        foreach ($classes as $class) {
            foreach ([null, [], [1], ['more' => 5]] as $arguments) {
                $ways = [
                    'all' => fn($s) => $s->fetchAll(PDO::FETCH_CLASS, $class, $arguments),
                    'late' => fn($s) => $s->fetchAll(PDO::FETCH_CLASS | PDO::FETCH_PROPS_LATE, $class, $arguments),
                    'mode' => fn($s) => [$s->setFetchMode(PDO::FETCH_CLASS, $class, $arguments), $s->fetch()],
                    'mode all' => fn($s) => [$s->setFetchMode(PDO::FETCH_CLASS, $class, $arguments), $s->fetchAll()],
                    'query' => fn($s) => $db->query($sql, PDO::FETCH_CLASS, $class, $arguments)->fetch(),
                    'object' => fn($s) => $s->fetchObject($class, $arguments),
                ];
                foreach ($ways as $way => $fetch) {
                    echo json_encode([$class, $arguments]), " $way: ";
                    $statement = $db->query($sql);
                    try { echo json_encode($fetch($statement)); }
                    catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(); }
                    echo ' ', json_encode($statement->fetch(PDO::FETCH_NUM)), "\n";
                }
            }
        }
    }

    echo "== without a class\n";
    $statement = $db->query('SELECT id, name FROM t');
    while ($row = $statement->fetchObject()) { $row->name .= '!'; $kept[] = $row; }
    print_r($kept);
    var_dump($row, $kept[0] === $kept[1]);
    var_dump($statement->fetchObject(), $statement->errorCode());

    echo "== arguments\n";
    foreach ([['Shop\Item', []], ['Shop\Item', [1]], ['Counted', ['given']], ['Counted', ['more' => 'named']], [null, []], [null, [1]]] as $arguments) {
        for ($i = 0; $i < 2; $i++) {
            $statement = $db->query('SELECT id FROM t');
            try { show($statement->fetchObject(...$arguments)); show($statement->fetchObject(...$arguments)); }
            catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
            show($statement->fetchObject(class: 'Shop\Item'));
        }
    }
    foreach ([12, 1.5, true] as $wrong) {
        try { show($db->query('SELECT id FROM t')->fetchObject($wrong)); }
        catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
    }

    echo "== mixed with other methods\n";
    $statement = $db->prepare('SELECT id, name FROM t WHERE id >= ?');
    for ($i = 0; $i < 3; $i++) {
        $statement->execute([$i]);
        show($statement->fetchObject('Shop\Item'));
        echo json_encode($statement->fetch(PDO::FETCH_ASSOC)), "\n";
        $statement->setFetchMode(PDO::FETCH_CLASS, 'Counted', ['mode']);
        show($statement->fetchObject('Shop\Item'));
        show($statement->fetch());
        $statement->setFetchMode(PDO::FETCH_NUM);
        $statement->closeCursor();
        show($statement->fetchObject('Shop\Item'));
    }
    show($db->prepare('SELECT 1 AS id')->fetchObject('Shop\Item'));

    echo "== attributes\n";
    $db->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
    show($db->query('SELECT * FROM t')->fetchObject('Loose'));
    show($db->query('SELECT * FROM t')->fetchObject('Typed'));
    $db->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, false);
    $db->setAttribute(PDO::ATTR_CASE, PDO::CASE_UPPER);
    show($db->query('SELECT * FROM t')->fetchObject('Loose'));
    $db->setAttribute(PDO::ATTR_CASE, PDO::CASE_NATURAL);
    $db->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_TO_STRING);
    show($db->query('SELECT * FROM t')->fetchObject('Loose'));
    $db->setAttribute(PDO::ATTR_ORACLE_NULLS, PDO::NULL_NATURAL);

    echo "== an error in a later row\n";
    foreach ([PDO::ERRMODE_SILENT, PDO::ERRMODE_WARNING, PDO::ERRMODE_EXCEPTION] as $mode) {
        $db->setAttribute(PDO::ATTR_ERRMODE, $mode);
        $statement = $db->query('SELECT id, CASE WHEN id = 2 THEN abs(-9223372036854775807 - 1) ELSE id END AS name FROM t');
        for ($i = 0; $i < 3; $i++) {
            try { show($statement->fetchObject('Shop\Item')); }
            catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
            echo json_encode($statement->errorInfo()), "\n";
        }
    }
    $modes = [[], [PDO::FETCH_NUM], [PDO::FETCH_COLUMN], [PDO::FETCH_COLUMN, 1], [PDO::FETCH_CLASS, 'Shop\Item'], [PDO::FETCH_CLASS, 'Magic'],
        [PDO::FETCH_OBJ], [PDO::FETCH_GROUP | PDO::FETCH_NUM], [PDO::FETCH_FUNC, fn($id) => $id]];
    foreach ([PDO::ERRMODE_SILENT, PDO::ERRMODE_WARNING, PDO::ERRMODE_EXCEPTION] as $mode) {
        $db->setAttribute(PDO::ATTR_ERRMODE, $mode);
        foreach ([2, 5, 9000] as $at) {
            $statement = $db->prepare("WITH RECURSIVE c(id) AS (SELECT 1 UNION ALL SELECT id + 1 FROM c WHERE id < 9010)
                SELECT id, CASE WHEN id = $at THEN abs(-9223372036854775807 - 1) ELSE id END AS name FROM c");
            foreach ($modes as $number => $arguments) {
                foreach (['none', 'fetch', 'fetchColumn', 'fetchObject'] as $before) {
                    echo "$mode $at $number $before: ";
                    $statement->execute();
                    try {
                        if ($before !== 'none') { echo json_encode($statement->$before()); }
                        echo json_encode($statement->fetchAll(...$arguments));
                    } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(); }
                    echo json_encode($statement->errorInfo()), json_encode($statement->fetch(PDO::FETCH_NUM)), "\n";
                }
            }
            foreach (['fetch', 'fetchColumn', 'fetchObject'] as $method) {
                $statement->execute();
                for ($i = 0; $i < 6; $i++) {
                    try { echo json_encode($statement->$method()); }
                    catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(); }
                }
                echo "\n";
            }
        }
    }
    var_dump(Counted::$made);
}
