<?php
// n <= 31
// `LIMIT` in a namespace means the global constant until `App\LIMIT` exists.
// A class constant keeps the value of its first use in the request, and what
// one request defines or used first means nothing to the next.
namespace App;

interface HasLimit { const FROM_INTERFACE = E_ERROR + 0; }
trait Limited { const FROM_TRAIT = E_ERROR + 0; public $own = E_ERROR + 0; public static $shared = [E_ERROR]; }
class Direct { const X = E_ERROR; const TEXT = 'limit ' . E_ERROR; }
class Mine { const X = LIMIT; const TEXT = 'limit ' . LIMIT; }
class Chain { const FIRST = E_ERROR + 0; const SECOND = self::FIRST + 1; const THIRD = [self::SECOND, Direct::X, E_ERROR]; }
class Far { const X = [Chain::THIRD, Mine::X, E_WARNING]; }
class Base { const X = E_ERROR + 0; const LATE = [self::X, E_ERROR]; }
class Child extends Base implements HasLimit { const OVER = [parent::X, self::X, E_ERROR]; }
class First { use Limited; }
class Second { use Limited; }
enum Level: int {
    case Low = 1;
    const X = E_ERROR + 0;
    const LOWEST = [self::Low, E_ERROR];
}
class Props { public $a = E_ERROR + 0; public $b = [E_ERROR, Direct::X]; }
class MoreProps extends Props { public $c = E_ERROR + 0; }
class Statics { public static $a = E_ERROR + 0; public static $b = [E_ERROR, Mine::X]; }
class MoreStatics extends Statics { public static $c = E_ERROR + 0; }
class Unused { const X = E_ERROR + 0; }
class Booted { const X = E_ERROR + 0; const ALSO = [self::X, E_ERROR]; public $a = E_ERROR + 0; public static $b = E_ERROR + 0; }
class Native { const X = \E_ERROR + 0; const LITERAL = 10; }

\define('LIMIT', 10);
$booted = [Booted::X, Booted::ALSO, new Booted, Booted::$b];
\Phera\snapshot();
$n = (int) ($_GET['n'] ?? getenv('SNAPSHOT_REUSE_N'));

function show($name, $value) { echo '  ', $name, ' ', json_encode($value), "\n"; }
function by_name() {
    show('direct', [Direct::X, Direct::TEXT, Mine::X, Mine::TEXT]);
    show('chain', [Chain::THIRD, Chain::SECOND, Chain::FIRST]);
    show('far', Far::X);
    show('interface', [Child::FROM_INTERFACE, HasLimit::FROM_INTERFACE]);
    show('trait', [First::FROM_TRAIT, Second::FROM_TRAIT, new First, Second::$shared, First::$shared]);
}
function inherited() {
    show('child', [Child::X, Child::LATE, Child::OVER, Base::X]);
    show('enum', [Level::X, Level::LOWEST]);
}
function objects() {
    show('properties', [new Props, new MoreProps]);
    show('statics', [Statics::$a, Statics::$b, MoreStatics::$a, MoreStatics::$c]);
}
function indirectly() {
    $class = Direct::class; $object = new Base;
    show('by class name', [$class::X, constant($class . '::TEXT'), constant('App\Level::X')]);
    show('by object', [$object::X, $object::LATE]);
    show('reflection', [
        (new \ReflectionClass(Chain::class))->getConstants(),
        (new \ReflectionClassConstant(Child::class, 'X'))->getValue(),
        (new \ReflectionClass(HasLimit::class))->getConstant('FROM_INTERFACE'),
    ]);
}
function always() {
    global $booted;
    show('booted', [$booted, Booted::X, Booted::ALSO, Booted::$b]);
    show('global', [Native::X, Native::LITERAL, \E_ERROR]);
}
function read($which) {
    // Each request starts with another part.
    $parts = [by_name(...), inherited(...), objects(...), indirectly(...)];
    if ($which & 4) $parts = array_reverse($parts);
    if ($which & 8) $parts = [$parts[2], $parts[0], $parts[3], $parts[1]];
    foreach ($parts as $part) $part();
    always();
}
if ($n & 1) { echo "before\n"; $n & 16 ? inherited() : read($n); }
if ($n & 2) \define('App\E_ERROR', 100 + $n);
if ($n & 16) \define('App\LIMIT', 200 + $n);
echo "between\n"; read($n);
if (!($n & 2)) \define('App\E_ERROR', 300 + $n);
if ($n & 4) \define('App\E_WARNING', 400 + $n);
echo "after\n"; read($n + 4);
show('first use', [Unused::X, Far::X]);
