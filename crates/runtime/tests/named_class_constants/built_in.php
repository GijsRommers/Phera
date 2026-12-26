<?php
namespace App\Data;
use PDO; use PDO as Db; use DateTimeInterface as D;
class Mine extends \PDO { const int FETCH_ASSOC = 42; const OWN = PDO::FETCH_NUM; function __construct() {}
    function all() { return [self::FETCH_ASSOC, parent::FETCH_ASSOC, static::FETCH_ASSOC, self::FETCH_NUM, self::OWN, PDO::FETCH_ASSOC, namespace\PDO2::X, Mine::FETCH_NUM]; } }
class PDO2 { const X = 'x' . PDO::FETCH_ASSOC; const Y = [PDO::FETCH_ASSOC => D::ATOM]; public int $p = PDO::FETCH_OBJ; static $s = Db::FETCH_BOTH; }
enum Mode: int { case A = PDO::FETCH_ASSOC; case B = PDO::FETCH_NUM; const Z = PDO::FETCH_OBJ; }
#[\Attribute] class At { function __construct(public $v) {} }
#[At(PDO::FETCH_COLUMN)]
function f(int $mode = PDO::FETCH_ASSOC, $x = Db::PARAM_INT | PDO::PARAM_STR, $d = D::ATOM, $m = Mode::A) { static $z = PDO::PARAM_LOB; return [$mode, $x, $d, $m, $z++]; }
var_dump((new Mine)->all(), PDO2::X, PDO2::Y, (new PDO2)->p, PDO2::$s, Mode::A, Mode::from(PDO::FETCH_NUM), Mode::Z, f(), f(1));
$r = new \ReflectionFunction('App\Data\f');
foreach ($r->getParameters() as $p) { var_dump($p->getDefaultValueConstantName(), $p->getDefaultValue(), $p->isDefaultValueConstant()); }
var_dump($r->getAttributes()[0]->newInstance(), $r->getAttributes()[0]->getArguments());
function g($m) { return match ($m) { PDO::FETCH_ASSOC => 'assoc', PDO::FETCH_NUM, Db::FETCH_OBJ => 'num or obj', default => 'other' }; }
function h($m) { switch ($m) { case PDO::FETCH_ASSOC: return 1; case PDO::FETCH_NUM: return 2; } return 0; }
foreach ([1, 2, 3, 4, 5, '2', '3', null, true] as $m) echo g($m), ' ', h($m), "\n";
echo PDO::FETCH_ASSOC . D::ATOM, "\n", D::ATOM[2], "\n", -PDO::FETCH_NUM, "\n", PDO::FETCH_ASSOC <=> PDO::FETCH_NUM, "\n";
var_dump(PDO::FETCH_ASSOC ? 'yes' : 'no', !PDO::FETCH_LAZY, PDO::FETCH_ASSOC ?? 'null', isset(D::ATOM[3]), D::ATOM[99] ?? 'unset', [PDO::FETCH_NUM => 1, ...[PDO::FETCH_ASSOC => 2]]);
if (PDO::FETCH_ASSOC === 2) echo "is 2\n"; else echo "not 2\n";
while (PDO::PARAM_NULL) { echo "never\n"; }
do { echo "once\n"; } while (PDO::PARAM_NULL);
for ($i = PDO::FETCH_LAZY; $i < PDO::FETCH_BOTH; $i++) echo $i; echo "\n";
function &ref() { static $a = [PDO::FETCH_ASSOC]; return $a; }
function byref(&$x) { $x++; }
try { byref(PDO::FETCH_ASSOC); } catch (\Error $e) { echo $e->getMessage(), "\n"; }
