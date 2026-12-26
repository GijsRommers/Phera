<?php
// Literal constants are values from the moment their class is declared; the
// checks and messages around reading them stay those of every other constant.
set_error_handler(function ($code, $message) {
    echo "[$code] $message\n";
    return true;
});
spl_autoload_register(function ($class) {
    echo "autoload $class\n";
    if ($class === 'First') { eval('class First { const A = "first"; }'); }
    if ($class === 'Second') { eval('class Second { const B = "second", C = First::A . "+" . self::B; }'); }
});
function show(string $what, callable $read): void {
    try {
        echo $what, ' = ';
        var_dump($read());
    } catch (Error $error) {
        echo get_class($error), ': ', $error->getMessage(), "\n";
    }
}

// A trait's constant is read through the class that uses the trait only.
trait Limits {
    const LIMIT = 10;
    protected const HIDDEN = 'hidden';
    const TWICE = self::LIMIT * 2;
    function limits() { return [self::LIMIT, static::LIMIT, self::HIDDEN, self::TWICE]; }
}
class Queue { use Limits; }
class ShortQueue extends Queue { const LIMIT = 3; }
class ReadsTrait { const LIMIT = Limits::LIMIT; const LIST = [1, Limits::LIMIT]; }
show('Queue::LIMIT', fn() => Queue::LIMIT);
show('Limits::LIMIT', fn() => Limits::LIMIT);
show('Limits::LIMIT again', fn() => Limits::LIMIT);
show('$trait::LIMIT', function () { $trait = 'Limits'; return $trait::LIMIT; });
show("constant('Limits::LIMIT')", fn() => constant('Limits::LIMIT'));
show('ReadsTrait::LIMIT', fn() => ReadsTrait::LIMIT);
show('ReadsTrait::LIST', fn() => ReadsTrait::LIST);
show('limits', fn() => json_encode([(new Queue)->limits(), (new ShortQueue)->limits()]));
show('Queue::HIDDEN', fn() => Queue::HIDDEN);
var_dump(defined('Limits::LIMIT'), defined('Queue::LIMIT'), defined('Queue::HIDDEN'));

// A literal that its type converts is converted, one it takes is taken.
class Typed {
    const float RATE = 1;
    const float HALF = 0.5;
    const int|float EITHER = 2;
    const ?string NONE = null;
    const array LIST = ['a' => [1, 2.0, null], 5 => true];
    const iterable MANY = [1];
    const mixed ANY = 'any';
    const float SUM = self::RATE + self::EITHER;
}
show('Typed', fn() => [Typed::RATE, Typed::HALF, Typed::EITHER, Typed::NONE, Typed::LIST, Typed::MANY, Typed::ANY, Typed::SUM]);
show('reflected', fn() => (new ReflectionClass('Typed'))->getConstants());

// Who may read a constant does not depend on whether it is ready.
class Guarded {
    private const SECRET = 'secret';
    protected const FAMILY = 'family';
    const SHOWN = self::SECRET . '/' . self::FAMILY;
}
class Relative extends Guarded {
    const FAMILY_TOO = parent::FAMILY . '!';
    const STOLEN = Guarded::SECRET;
    const LOOSE = Relative::SECRET;
}
class Stranger { const STOLEN = Guarded::SECRET; const FAMILY = [Guarded::FAMILY]; }
show('Guarded::SHOWN', fn() => Guarded::SHOWN);
show('Guarded::SECRET', fn() => Guarded::SECRET);
show('Guarded::FAMILY', fn() => Guarded::FAMILY);
show('Relative::FAMILY_TOO', fn() => Relative::FAMILY_TOO);
show('Relative::STOLEN', fn() => Relative::STOLEN);
show('Relative::LOOSE', fn() => Relative::LOOSE);
show('Stranger::STOLEN', fn() => Stranger::STOLEN);
show('Stranger::FAMILY', fn() => Stranger::FAMILY);

// A deprecated literal still says so, on every read.
class Old {
    #[Deprecated('use NOW', since: '2.0')]
    const BEFORE = 1;
    const NOW = 2;
    const BOTH = [self::NOW, self::BEFORE];
}
show('Old::BEFORE', fn() => Old::BEFORE);
show('Old::BEFORE', fn() => Old::BEFORE);
show('Old::BOTH', fn() => Old::BOTH);
show('Old::BOTH', fn() => Old::BOTH);

// Constants that lead back to themselves are found through ready ones.
class Circle {
    const START = 'start';
    const A = self::START . self::B;
    const B = self::START . Circle::A;
    const OWN = [self::START, self::OWN];
}
foreach (['A', 'B', 'A'] as $name) {
    try { echo Circle::{$name}; } catch (Error $error) { echo substr($error->getMessage(), 0, 40), "\n"; }
}
show('Circle::OWN', fn() => Circle::OWN);
show('Circle::START', fn() => Circle::START);

// Enums: literals beside the cases, and cases inside constants.
enum Level: string {
    const FALLBACK = 'low';
    const DEFAULT = self::Low;
    const NAMES = [self::FALLBACK => self::Low->name, 'high' => self::High->value];
    case Low = 'low';
    case High = 'hi' . 'gh';
}
enum Plain { const ONE = 1; const FIRST = self::A; case A; }
enum Twice: string {
    const SAME = 'same';
    const OTHER = 'other';
    case A = self::SAME;
    case B = Twice::SAME;
}
show('Level::FALLBACK', fn() => Level::FALLBACK);
show('Level::NAMES', fn() => Level::NAMES);
show('Level::DEFAULT', fn() => Level::DEFAULT === Level::from(Level::FALLBACK));
show('Plain', fn() => [Plain::ONE, Plain::FIRST]);
show('Twice::OTHER', fn() => Twice::OTHER);
show('Twice::OTHER again', fn() => Twice::OTHER);

// Interfaces, inheritance, and every way to name the class.
interface HasSize { const SIZE = 7; const SIZES = [self::SIZE, self::SIZE + 1]; }
abstract class Shape implements HasSize { const NAME = 'shape'; static function name() { return static::NAME; } }
final class Box extends Shape { const NAME = 'box'; const FULL = parent::NAME . ':' . self::NAME . ':' . self::SIZE; }
$box = new Box; $name = 'NAME'; $class = 'bOx';
show('Box', fn() => [Box::SIZE, Box::SIZES, Box::name(), Shape::name(), $box::NAME, $class::NAME, Box::{$name}, Box::FULL, constant('box::FULL')]);
show('anonymous', fn() => (new class extends Shape { const NAME = 'none'; const L = [self::NAME => parent::NAME]; })::L);
show('missing', fn() => Box::MISSING);
class Points { const AT = Box::MISSING; const GONE = [Box::NAME, Gone::X]; }
show('Points::AT', fn() => Points::AT);
show('Points::GONE', fn() => Points::GONE);

// Classes are loaded in the order the expression names them.
class Loads { const ALL = [Second::B, First::A, Second::C]; public $all = Second::B . First::A; }
show('Loads::ALL', fn() => Loads::ALL);
show('new Loads', fn() => (new Loads)->all);

// An array taken from a constant is the reader's own.
class Holder { const LIST = ['b' => [2, 1], 'a' => []]; public array $list = self::LIST; static $shared = self::LIST; }
function change(array $list) { $list['b'][] = 3; ksort($list); foreach ($list as &$item) { $item[] = 'x'; } return $list; }
$copy = Holder::LIST; $inner = &$copy['b']; $inner[0] = 'changed'; Holder::$shared['b'] = null;
$holder = new Holder; $holder->list['c'] = 1;
show('Holder', fn() => json_encode([change(Holder::LIST), $copy, Holder::$shared, $holder->list, new Holder, Holder::LIST]));
