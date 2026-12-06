--TEST--
Prepared calls preserve static identity, positional path semantics and native fallbacks
--FILE--
<?php
namespace WaveOne;

function seed(): int {
    echo "initialize\n";
    return 40;
}

function &counter(): int {
    static $number = seed();
    return $number;
}

function localCounter(): \Closure {
    return function () {
        static $number = 0;
        return ++$number;
    };
}

function recurse(int $depth): int {
    static $number = $depth === 0 ? 8 : recurse($depth - 1) + 1;
    return $number;
}

$number =& counter();
$number++;
$callable = counter(...);
echo counter(), ' ', $callable(), "\n";
$a = localCounter();
$b = localCounter();
echo $a(), $a(), $b(), "\n";
echo recurse(4), ' ', recurse(2), "\n";

trait Inner {}
trait Outer { use Inner; }
class Base {
    use Outer;
    private static int $number = 17;

    private function format($value): string {
        return is_object($value) ? get_class($value) : "base/$value";
    }

    public function throughPath(string $name, string $key): void {
        static $row = [['item' => 5]];
        echo $this->$name($row[0][$key]), "\n";
        echo $this->$name(self::$number), "\n";
        echo $this->$name($this), "\n";
    }

    public function __get($name) { return "magic/$name"; }
}

class Child extends Base {
    public function format($value): string { return "child/$value"; }
    public function change(&$value): void { $value++; }
    public function __call($name, $args) { return "$name/$args[0]"; }
}

$object = new Child;
$object->throughPath('FoRmAt', 'item');
$name = 'change';
$row = ['item' => 21];
$object->$name($row['item']);
$name = 'missing';
echo $object->$name($row['item']), "\n";
$name = 'format';
echo $object->$name($object->unknown), "\n";
set_error_handler(function ($level, $message) { echo "$message\n"; });
echo $object->$name($row['absent']), "\n";
restore_error_handler();

$haystack = ['01', 25, false, 'word'];
$matches = [];
foreach ([1, '1.0', '01', '1e1000', 'word', 'WORD', null] as $value) {
    $matches[] = (int) \in_array($value, $haystack)
        . (int) \in_array($value, $haystack, false)
        . (int) \in_array($value, $haystack, true);
}
echo implode(' ', $matches), "\n";
foreach (["\v+01.0e2\f", '0x10', '00', '1e', '1e9999', ".", "\xa01", "1\0", INF, false, []] as $value) {
    echo (int) \is_numeric($value);
}
echo "\n";

foreach ([Base::class, $object, Outer::class] as $type) {
    echo implode(',', array_keys(class_uses($type))), "\n";
}
spl_autoload_register(function ($name) {
    echo "load $name\n";
    if ($name === __NAMESPACE__ . '\\Loaded') {
        eval('namespace WaveOne; class Loaded { use Outer; }');
    } else {
        eval('namespace WaveOne; class LoadedMethod { public function Probe() {} }');
    }
});
echo implode(',', array_keys(class_uses(__NAMESPACE__ . '\\Loaded'))), "\n";
var_dump(method_exists(__NAMESPACE__ . '\\LoadedMethod', 'PROBE'));
var_dump(method_exists($object, 'change'));

$map = new \WeakMap;
$map[$object] = null;
var_dump($map->offsetExists($object), $map->offsetGet($object));
$map[$object] = 123;
var_dump($map->offsetExists($object), $map->offsetGet($object));
try {
    $map->offsetExists('invalid');
} catch (\TypeError $error) {
    echo $error->getMessage(), "\n";
}
try {
    $map->offsetGet('invalid');
} catch (\TypeError $error) {
    echo $error->getMessage(), "\n";
}
?>
--EXPECT--
initialize
41 41
121
8 8
base/5
base/17
WaveOne\Child
missing/22
child/magic/unknown
Undefined array key "absent"
child/
110 110 111 000 111 000 110
10101000100
WaveOne\Outer

WaveOne\Inner
load WaveOne\Loaded
WaveOne\Outer
load WaveOne\LoadedMethod
bool(true)
bool(true)
bool(false)
NULL
bool(true)
int(123)
WeakMap key must be an object
WeakMap key must be an object
