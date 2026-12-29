--TEST--
class constants read in hot functions
--FILE--
<?php
interface Limits { const MAX = 40; const NAMES = ['a', 'b']; }
abstract class Base implements Limits {
    protected const STEP = 2;
    private const HIDDEN = 'base';
    const LATE = self::STEP * 10 + Other::VALUE;
    public function hidden() { return self::HIDDEN; }
    public function step(): int { return self::STEP; }
    public function late(): int { return self::LATE; }
}
class Child extends Base {
    const HIDDEN = 'child';
    const RATE = 1.5;
    const NOTHING = null;
    const YES = true;
    protected const STEP = 3;
    public function own() { return self::HIDDEN; }
    public function above(): int { return parent::STEP; }
    public function called(): int { return static::STEP; }
    public function rate(int $n): float { return self::RATE * $n; }
    public function names(): array { return self::NAMES; }
    public function flags() { return [self::NOTHING, self::YES, self::MAX]; }
    public function kind(Kind $kind): int { return $kind === Kind::Good ? 1 : ($kind === Plain::B ? 2 : 0); }
}
enum Kind: string { case Good = 'g'; case Bad = 'b'; const FIRST = self::Good; }
enum Plain { case A; case B; }
trait Named { public const TAG = 'tag'; public function tag() { return self::TAG . self::class; } }
class UserA { use Named; }
class UserB { use Named; }
class Old { #[\Deprecated("use NEW")] const OLD = 7; const NEW = 8; static function read() { return self::OLD; } }

spl_autoload_register(function ($name) { echo "autoload $name\n"; if ($name === 'Other') { eval('class Other { const VALUE = 5; }'); } });

class_exists('Other');
function loop(Child $c, int $n) {
    $sum = 0; $text = ''; $rate = 0.0;
    for ($i = 0; $i < $n; $i++) {
        $sum += $c->step() + $c->above() + $c->called() + Limits::MAX + Child::MAX;
        $rate += $c->rate($i) + Child::RATE;
        $text = $c->hidden() . $c->own();
        $names = $c->names(); $names[] = $i;
        $sum += count($names) + count(Child::NAMES);
        $sum += $c->kind(Kind::Good) + $c->kind(Kind::Bad) * 3;
    }
    return [$sum, $rate, $text, $names, $c->flags()];
}
var_dump(loop(new Child, 5000) === loop(new Child, 5000));
echo json_encode(loop(new Child, 5000)), "\n";
function late(Child $c, int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { if ($i > 2000) { $s += $c->late(); } } return $s; }
var_dump(late(new Child, 4000));
function tags(array $users, int $n) { $o = ''; for ($i = 0; $i < $n; $i++) { $o = ''; foreach ($users as $u) { $o .= $u->tag(); } } return $o; }
var_dump(tags([new UserA, new UserB], 3000));
function cases(int $n) { $x = null; $c = 0; for ($i = 0; $i < $n; $i++) { $x = $i % 2 ? Kind::FIRST : Kind::Bad; if ($x === Kind::Good) { $c++; } $p = Plain::A; } return [$x, $c, $p]; }
var_dump(cases(3001));
// Out of sight, missing, deprecated: found late in a hot loop.
class Peek { static function at(int $i) { return $i < 2500 ? 0 : Base::STEP; } static function private(int $i) { return $i < 2500 ? 0 : Base::HIDDEN; } static function none(int $i) { return $i < 2500 ? 0 : Base::NOPE; } static function gone(int $i) { return $i < 2500 ? 0 : Gone::X; } }
foreach (['at', 'private', 'none', 'gone'] as $m) {
    try { $s = 0; for ($i = 0; $i < 3000; $i++) { $s += Peek::$m($i); } } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), ' line ', $e->getLine(), " i=$i\n", $e->getTraceAsString(), "\n"; }
}
$hits = 0; set_error_handler(function ($no, $m) use (&$hits) { if ($hits++ === 0) echo $m, "\n"; return true; });
function old(int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += Old::OLD + Old::read() + Old::NEW; } return $s; }
var_dump(old(2000), $hits);
// The register's old value has a destructor.
class D { public function __construct(public int $n) {} function __destruct() { global $log; $log[] = $this->n . Child::MAX; } }
function over(int $n) { for ($i = 0; $i < $n; $i++) { $x = new D($i); $x = Child::MAX; $x = $x + 1; } return $x; }
var_dump(over(2500), count($log), $log[2499], $log[0]);
// Copy-on-write of an array constant, and one as an argument of `new`.
class Box { const LIST = [1, [2, 3]]; public function __construct(public array $l, public $k) {} static function make($k) { return new Box(self::LIST, $k); } }
function boxes(int $n) { for ($i = 0; $i < $n; $i++) { $b = Box::make($i); $b->l[1][0] = $i; $l = Box::LIST; $l[0]++; } return [$b, $l, Box::LIST]; }
echo json_encode(boxes(2500)), "\n";
$f = function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $s += self::STEP; } return $s; };
var_dump(Closure::bind($f, null, Child::class)(3000), Closure::bind($f, null, Base::class)(3000));
--EXPECTF--
autoload Other
bool(true)
[465000,18753750,"basechild",["a","b",4999],[null,true,40]]
int(49975)
string(16) "tagUserAtagUserB"
array(3) {
  [0]=>
  enum(Kind::Bad)
  [1]=>
  int(1500)
  [2]=>
  enum(Plain::A)
}
Error: Cannot access protected constant Base::STEP line 56 i=2500
#0 %s(58): Peek::at(2500)
#1 {main}
Error: Cannot access private constant Base::HIDDEN line 56 i=2500
#0 %s(58): Peek::private(2500)
#1 {main}
Error: Undefined constant Base::NOPE line 56 i=2500
#0 %s(58): Peek::none(2500)
#1 {main}
autoload Gone
Error: Class "Gone" not found line 56 i=2500
#0 %s(58): Peek::gone(2500)
#1 {main}
Constant Old::OLD is deprecated, use NEW
int(44000)
int(4000)
int(41)
int(2500)
string(6) "249940"
string(3) "040"
[{"l":[1,[2499,3]],"k":2499},[2,[2,3]],[1,[2,3]]]
int(9000)
int(6000)
