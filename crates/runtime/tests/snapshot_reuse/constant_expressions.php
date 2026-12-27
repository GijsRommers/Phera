<?php
// n <= 9
// Most constant expressions mean the same in every request, and some do not:
// another class, constant, alias or enum case can have the same name.
namespace App;

enum Level: int {
    case Low = 1;
    case High = 2;
    const TOP = self::High;
    const LIMIT = 10 * 10;
}
trait Named {
    const LABEL = '<' . self::NAME . '>';
    public $label = self::NAME . '?';
    public static $labels = [self::NAME => self::LABEL];
}
class First { use Named; const NAME = 'first'; const LIMIT = 1 + 0; }
class Second { use Named; const NAME = 'second'; const LIMIT = 1 + 1; }
class Base {
    const NAME = 'base';
    const FULL = self::NAME . ' of ' . self::class;
    const SIZES = ['kb' => 1 << 10, 'mb' => 1 << 20];
    public $bytes = 20 * 1024;
    public float $rate = self::SIZES['kb'] + 1;
    public float $whole = 2 * 3;
    protected array $sizes = self::SIZES + ['gb' => 1 << 30];
    public $name = self::NAME . self::class;
    function sizes() { $this->sizes['kb']++; return $this->sizes; }
}
class Child extends Base {
    const NAME = 'child';
    const BOTH = [parent::NAME, self::NAME, parent::FULL, First::LABEL, Second::LABEL];
    public $both = self::BOTH;
}
class Reader {
    const OTHER = Other::LIMIT * 2;
    const CHAIN = [self::OTHER, Other::class => Other::LIMIT];
    const DEEPER = [self::CHAIN, First::LIMIT + 0];
    const FLAGS = JSON_HEX_TAG | JSON_HEX_APOS;
    const QUALIFIED = [\JSON_HEX_TAG, \PHP_INT_SIZE];
    const OWN = LIMIT . '!';
    const ALIASED = Nick::LIMIT + 0;
    const CASES = [Level::High, 'top' => Level::TOP];
    const VALUE = Level::High->value;
    const OF_ENUM = Level::LIMIT + 1;
    const COUNT = static function () { static $calls = 0; return ++$calls; };
    const LENGTH = \strlen(...);
    #[\Deprecated] const OLD = 'old';
    const USES_OLD = self::OLD . '!';
}
class Broken {
    const DIVIDED = 1 % (Other::LIMIT - 3);
    const TWISTED = self::TWISTED . '';
}
// PHP evaluates every constant of a class before its first object,
// so what can fail has a class of its own.
class Filled {
    public $other = Other::LIMIT;
    public $flags = JSON_HEX_TAG + 0;
    public $case = Level::High;
    public ?Level $typed = Level::TOP;
}
class Stored { public static $static = [Other::LIMIT, LIMIT]; }
class Mistyped { public int $number = Other::TEXT; }
class Wide { const ALL = [First::LIMIT, Second::LIMIT, Base::NAME, Child::NAME, Nick::LIMIT, Other::LIMIT, Level::LIMIT]; }

$booted = [Child::BOTH, Base::SIZES, new Base];
\Phera\snapshot();
$n = (int) ($_GET['n'] ?? getenv('SNAPSHOT_REUSE_N'));

set_error_handler(function ($level, $message) { echo "  reported $level $message\n"; return true; });
spl_autoload_register(function ($name) use ($n) {
    echo "  load $name\n";
    if ($name !== 'App\Other' || $n === 8) return;
    // Two requests may give their classes the same number.
    if ($n % 2) eval('namespace App; class Unrelated { const LIMIT = 77; }');
    eval("namespace App; class Other { const LIMIT = $n; const TEXT = " . ($n === 5 ? '5' : "'text'") . '; }');
});
if ($n !== 7) define('App\LIMIT', "limit $n");
if ($n === 2 || $n === 3) define('app\JSON_HEX_TAG', $n * 1000);
if ($n === 4) define('App\UNRELATED', 1);
if ($n !== 6) class_alias($n % 2 ? First::class : Second::class, 'App\Nick');

function attempt($name, $read) {
    try { $value = $read(); } catch (\Throwable $error) { $value = $error::class . ': ' . $error->getMessage(); }
    echo $name, ' ', is_string($value) ? $value : json_encode($value), "\n";
    return $value;
}
function everything() {
    echo 'loaded ', json_encode(class_exists('App\Other', false)), "\n";
    foreach (['FLAGS', 'QUALIFIED', 'OWN', 'ALIASED', 'VALUE', 'OF_ENUM', 'USES_OLD', 'DEEPER', 'CHAIN', 'OTHER', 'CASES'] as $name) {
        attempt($name, fn() => constant(Reader::class . '::' . $name));
    }
    attempt('named', fn() => [Reader::OTHER, Reader::FLAGS, Reader::OWN, Reader::ALIASED, Reader::VALUE]);
    attempt('same cases', fn() => [Reader::CASES[0] === Level::High, Reader::CASES['top'] === Level::High]);
    attempt('closure', fn() => [(Reader::COUNT)(), (Reader::COUNT)(), (Reader::LENGTH)('four')]);
    attempt('divided', fn() => Broken::DIVIDED);
    attempt('twisted', fn() => Broken::TWISTED);
    attempt('wide', fn() => Wide::ALL);
    attempt('static', fn() => Stored::$static);
    attempt('object', function () { $filled = new Filled; return [$filled, $filled->case === Level::High]; });
    attempt('mistyped', fn() => new Mistyped);
    attempt('traits', fn() => [new First, new Second, First::$labels, Second::$labels, First::LABEL, Second::LABEL]);
    attempt('classes', fn() => [new Base, new Child, Base::FULL, Child::FULL, Child::BOTH, (new Child)->sizes(), (new Base)->sizes()]);
    attempt('reflection', fn() => [(new \ReflectionClass(Base::class))->getConstants(), (new \ReflectionProperty(Child::class, 'both'))->getDefaultValue()]);
}
if ($n === 9) attempt('early', fn() => new Filled);
everything();
$sizes = Base::SIZES;
$sizes['kb'] = 'changed';
$booted[1]['mb'] = $n;
foreach ($booted[0] as &$label) $label = $n;
unset($label);
Second::$labels['second'] .= $n;
$object = new Child;
$object->both[] = $n;
everything();
attempt('changed', fn() => [$sizes, $booted, $object]);
