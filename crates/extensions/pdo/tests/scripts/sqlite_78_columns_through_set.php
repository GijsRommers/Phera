<?php
// Columns become properties as an assignment in the class itself would make
// them: `__set()` gets those the class does not declare, a hook its value.
function say($text) { echo "  $text\n"; }
class Magic { private $id = 'p'; protected $kept = 'k'; public $data = []; public function __set($k, $v) { $f = debug_backtrace()[1] ?? []; say("set $k = " . var_export($v, true) . ' from ' . ($f['class'] ?? '') . ($f['type'] ?? '') . ($f['function'] ?? '-')); $this->data[$k] = $v; } }
class Child extends Magic { public $name; }
class Inner extends Magic { public function __construct() { say('constructed with ' . count($this->data)); } }
class BareMagic { public function __set($k, $v) { say("bare $k"); } }
class Stores { public function __set($k, $v) { say("store $k"); $this->$k = $v; } }
class Deep { public function __set($k, $v) { if (strlen($k) < 6) { $this->{'_' . $k} = $v; } else { say("deep $k"); } } }
class Hook { public string $id { set { say("hook $value"); $this->id = "<$value>"; } } public $name; }
class TypedHook { public int $id { set(int|string $v) { say(get_debug_type($v)); $this->id = $v * 2; } } public ?string $name { set => strtoupper($value); } }
class Virtual { public $name { get => 'fixed'; } public $n; public $id; }
class VirtualSet { public $seen = []; public $name { set { $this->seen[] = $value; } } }
class GetOnly { public $id { get => $this->id . '!'; } }
class ParentHook extends Hook { public $n = 'own'; }
class Throwing { public $z; public function __set($k, $v) { say("throw at $k"); throw new Exception("no $k"); } public function __construct() { say('never constructed'); } }
class ThrowingHook { public $id; public $name { set { throw new LogicException("hook $value"); } } }
class Unsets { public $id = 1; public ?string $name = 'x'; public int $n; public function __construct() { unset($this->id, $this->name, $this->n); } public function __set($k, $v) { say("unset $k"); } }
class TypedSet { public $data = []; public function __set(string $k, int $v) { $this->data[$k] = $v; } }
class ByGet { private $values = []; public function __get($k) { say("get $k"); return $this->values[$k] ?? null; } public function __isset($k) { say("isset $k"); return true; } }
class Dynamic { public $declared; public function __set($k, $v) { say("dyn $k"); if ($k === 'id') { $this->declared = $v; } elseif (strlen($k) < 6) { $this->{$k . '2'} = $v; } } }
class Both { public $id { set { $this->id = $value; $this->other = $value; } } public function __set($k, $v) { say("both $k"); } }
class Tight { public int $id; public array $name = []; public function __set($k, $v) {} }
class Late { public readonly string $id; public function __construct() { $this->id = 'first'; } public function __set($k, $v) { say("late $k"); } }
#[AllowDynamicProperties] class Loose { public function __set($k, $v) { $this->$k = "loose $v"; } }

class Fetches { public static $from; public $rest = []; public function __set($k, $v) { if ($k === 'name') { $this->rest[] = self::$from->fetch(PDO::FETCH_NUM); } } }

set_error_handler(function ($no, $text) { say("[$text]"); return true; });
$db = new PDO('sqlite::memory:');
$sql = "SELECT 1 AS id, 'one' AS name, NULL AS n UNION ALL SELECT 2, 'two', 'x' UNION ALL SELECT 3, 'three', 'y'";
$classes = array_filter(get_declared_classes(), fn($class) => (new ReflectionClass($class))->isUserDefined() && $class !== 'Fetches');
$ways = [
    'fetchObject' => fn($s, $class) => [$s->fetchObject($class), $s->fetchObject($class), $s->fetch(PDO::FETCH_NUM)],
    'class' => fn($s, $class) => $s->fetchAll(PDO::FETCH_CLASS, $class),
    'late' => fn($s, $class) => $s->fetchAll(PDO::FETCH_CLASS | PDO::FETCH_PROPS_LATE, $class),
    'mode' => function ($s, $class) { $s->setFetchMode(PDO::FETCH_CLASS, $class); $all = []; foreach ($s as $row) { $all[] = $row; } return $all; },
];
foreach ($classes as $class) {
    foreach ($ways as $way => $fetch) {
        echo "$class $way\n";
        $statement = $db->query($sql);
        try { print_r($fetch($statement, $class)); echo json_encode($statement->fetch(PDO::FETCH_NUM)), "\n"; }
        catch (Throwable $e) { echo get_class($e), ': ', preg_replace('/, called in .*/', '', $e->getMessage()), "\n"; }
    }
}
echo "from the same statement\n";
Fetches::$from = $db->query($sql);
print_r(Fetches::$from->fetchObject('Fetches'));
var_dump(Fetches::$from->fetch(PDO::FETCH_NUM));

// Who calls, for a constructor, `__set()` and a hook.
class Traced {
    public $id { set { $this->id = $value; trace(); } }
    public function __construct() { trace(); }
    public function __set($k, $v) { trace(); }
}
class Refuses { public $id { set { throw new Exception('no'); } } }
class Number { public int $name; }
class Once { public readonly string $id; public $name; public $n; public function __construct() { $this->id = 'first'; } }
function trace() {
    foreach (array_slice(debug_backtrace(), 1) as $frame) {
        echo '  ', $frame['class'] ?? '', $frame['type'] ?? '', $frame['function'], json_encode($frame['args']), ' ', $frame['line'] ?? '-';
    }
    echo "\n";
}
function ways($db, $sql, $class) {
    yield fn() => $db->query($sql)->fetchObject($class);
    yield fn() => $db->query($sql)->fetchAll(PDO::FETCH_CLASS, $class);
    yield fn() => $db->query($sql, PDO::FETCH_CLASS, $class)->fetch();
    yield fn() => $db->query($sql, PDO::FETCH_CLASS | PDO::FETCH_PROPS_LATE, $class)->fetch();
    yield fn() => $db->query($sql, PDO::FETCH_CLASS | PDO::FETCH_PROPS_LATE, $class)->fetch(PDO::FETCH_CLASS);
    yield fn() => $db->query($sql, PDO::FETCH_CLASS, $class)->fetch(PDO::FETCH_CLASS | PDO::FETCH_PROPS_LATE);
    yield function () use ($db, $sql, $class) { foreach ($db->query($sql, PDO::FETCH_CLASS, $class) as $row) { return $row; } };
}
foreach (['Traced', 'Refuses', 'Number', 'Once'] as $class) {
    foreach (ways($db, 'SELECT 1 AS id, \'one\' AS name', $class) as $number => $way) {
        echo "$class $number\n";
        try { print_r($way()); }
        catch (Throwable $e) { echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n"; }
    }
}
echo "handler\n";
class Undeclared { public function __construct() {} }
set_error_handler(function ($no, $text) { echo "$text\n"; trace(); return true; });
foreach (ways($db, 'SELECT 1 AS id UNION ALL SELECT 2', 'Undeclared') as $way) { print_r($way()); }
