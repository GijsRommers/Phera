--TEST--
A class constant keeps its first value when a constant in the namespace is defined later
--FILE--
<?php
namespace App;

class Direct { const X = E_ERROR; const TEXT = 'limit ' . LIMIT; const UNUSED = E_ERROR + 0; }
class Chain { const FIRST = E_ERROR + 0; const SECOND = [self::FIRST, E_ERROR]; const UNUSED = [self::FIRST, E_ERROR]; }
class Child extends Chain { const OWN = [parent::FIRST, Direct::X, E_ERROR]; }
interface HasLimit { const X = E_ERROR + 0; }
enum Level: int { case Low = 1; const X = E_ERROR + 0; const BOTH = [self::Low, E_ERROR]; }
class Defaults { public $a = E_ERROR + 0; public static $b = [E_ERROR, LIMIT]; }
class More extends Defaults { public $c = E_ERROR + 0; }

\define('LIMIT', 10);
function used() {
    echo json_encode([
        Direct::X, Direct::TEXT, Chain::SECOND, Child::OWN, Child::SECOND, HasLimit::X,
        Level::X, Level::BOTH, new Defaults, Defaults::$b,
        constant(Direct::class . '::X'), (new \ReflectionClassConstant(Chain::class, 'FIRST'))->getValue(),
    ]), "\n";
}
used();
\define('App\E_ERROR', 100);
\define('App\LIMIT', 200);
used();
echo "first used now:\n";
echo json_encode([Direct::UNUSED, Chain::UNUSED, new More]), "\n";
--EXPECT--
[1,"limit 10",[1,1],[1,1,1],[1,1],1,1,[1,1],{"a":1},[1,10],1,1]
[1,"limit 10",[1,1],[1,1,1],[1,1],1,1,[1,1],{"a":1},[1,10],1,1]
first used now:
[100,[1,100],{"a":100,"c":100}]
