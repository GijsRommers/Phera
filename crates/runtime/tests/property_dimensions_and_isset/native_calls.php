<?php
declare(strict_types=1);

function failure(Closure $operation): void {
    try { $operation(); }
    catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; }
}

class ParentRecord {
    protected $id = 7;
    private $secret;
    public static function reader(&$value) {
        return static function ($amount) use (&$value) { return $value += $amount; };
    }
}
class ChildRecord extends ParentRecord {}
class PlainRecord { public $number = 1; }
class Sleeping {
    public $keep = 'yes';
    public $skip = 'no';
    public function __sleep() { echo "sleep\n"; return ['keep']; }
}
class Custom {
    public function __serialize(): array { echo "serialize\n"; return ['custom']; }
}
class Drop {
    public function __construct(private string $label) {}
    public function __destruct() { echo "drop $this->label\n"; }
}

spl_autoload_register(function($class) {
    echo "autoload $class\n";
    if ($class === 'LoadedRecord') { class LoadedRecord extends ChildRecord {} }
});
date_default_timezone_set('Europe/Brussels');
$map = new WeakMap;
$key = new stdClass;
$value = 2;
$callback = ChildRecord::reader($value);
for ($i = 0; $i < 3; ++$i) {
    $class = new ReflectionClass('LoadedRecord');
    $property = $class->getProperty('id');
    echo $property->getDeclaringClass()->name, ' ', (int)$class->hasProperty('id'), ' ', (int)$class->hasProperty('secret'), "\n";
    failure(fn() => $class->getProperty('missing'));
    $fn = new ReflectionFunction($callback);
    echo $fn->getClosureCalledClass()->name, ' ', $fn->getClosureUsedVariables()['value'], ' ', call_user_func($callback, 3), "\n";
    foreach (['bad', '2024-02-31', '2024-03-31'] as $input) {
        $date = DateTime::createFromFormat('!Y-m-d', $input);
        $errors = DateTime::getLastErrors();
        echo $errors === false ? 'clean' : $errors['warning_count'].'/'.$errors['error_count'];
        if ($date) {
            $zone = new DateTimeZone('UTC');
            echo ' ', (int)($date === $date->setTimezone($zone)), ' ', $date->format('c');
        }
        echo "\n";
    }
    $map->offsetSet($key, new Drop('old'));
    $map->offsetSet($key, new Drop('new'));
    echo "replaced\n";
    $map->offsetUnset($key);
    echo "removed\n";
    $a = new PlainRecord;
    echo serialize([$a, $a, ['a' => 3.5]]), "\n";
    $format = '%s-%04d';
    echo sprintf($format, strtr('aba', ['ab'=>'c','a'=>'b']), $i), ' ', strtr('abc', 'ab', 'de'), "\n";
    echo hash('sha256','abc'), ' ', serialize(array_unique(['a','a','b'])), "\n";
}
failure(fn() => new DateTimeZone('Invalid/Zone'));
failure(fn() => $map->offsetSet('bad', 1));
failure(fn() => $map->offsetUnset(null));
failure(fn() => sprintf('%s:%s', 'one'));
failure(fn() => strtr('a', 'b'));
failure(fn() => call_user_func('missing_callback'));
echo serialize([new Sleeping, new Custom]), "\n";
$cycle = [];
$cycle['self'] = &$cycle;
echo serialize([&$value, &$value, $cycle]), "\n";

function expression(int $a, int $b = 4, ?string $unused = null) { return $a + $b; }
function folded(int $a, int $b = 4, bool $unused = true): int { return $b * $a; }
function explicit_default(int $a = 1, int $b = 2): int { return $a - $b; }
function needs_conversion(int $a, float $b = 2) { return $a + $b; }
var_dump(expression(2), expression(2, 8), folded(3), explicit_default(4), needs_conversion(2));
$pattern = '%s.%s.%s.%04d.%s';
echo sprintf($pattern, 'a', 'b', 'c', 123, 'd'), "\n";
failure(fn() => sprintf('%s%s%s%s%s%s', 'a', 'b', 'c', 'd', 'e'));

class Sum {
    public function __construct(protected $left, protected $right) {}
    public function total() { return $this->left + $this->right; }
    public function change($value) { $this->right = $value; }
}
class HookedSum {
    public int $left = 3;
    public int $right { get { echo "read\n"; return 5; } }
    public function total() { return $this->left + $this->right; }
}
function totals($obj) {
    for ($i = 0; $i < 3; $i++) echo $obj->total(), "\n";
}
$sum = new Sum(4, 5);
totals($sum);
$sum->change("7");
totals($sum);
totals(new HookedSum);
$delta = 3;
$mapFn = fn($n) => $n + $delta;
for ($i = 0; $i < 3; ++$i) {
    echo serialize(array_map($mapFn, ['a'=>4, 'b'=>2])), "\n";
}
failure(fn() => array_map($mapFn, [1, []]));
