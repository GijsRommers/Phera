--TEST--
static properties read, written and stepped in hot functions
--FILE--
<?php
error_reporting(E_ALL & ~E_DEPRECATED & ~E_WARNING);
// Every case runs in a hot loop first, so that the fast tier has the function.
class Counter {
    public static int $made = 0;
    protected static ?Counter $instance = null;
    private static $any = 'none';
    public static float $ratio = 1.5;
    public static int $later;
    public static array $list = [];
    public function __construct(public string $label = 'c') { static::$made++; }
    public static function made(): int { return static::$made; }
    public static function get(): static { if (self::$instance === null) { self::$instance = new static('one'); } return self::$instance; }
    public static function forget(): void { self::$instance = null; }
    public static function any() { return self::$any; }
    public static function setAny($v) { return self::$any = $v; }
    public static function ratio() { return self::$ratio; }
    public static function setRatio($v) { return self::$ratio = $v; }
    public static function later() { return self::$later; }
    public static function setLater($v) { self::$later = $v; }
    public static function isLater() { return isset(self::$later); }
    public static function steps() { $a = self::$made++; $b = ++self::$made; $c = self::$made--; $d = --self::$made; return "$a $b $c $d"; }
    public static function push($v) { $l = self::$list; $l[] = $v; self::$list = $l; return count($l); }
}
class Redeclares extends Counter { public static int $made = 100; }
class Shares extends Counter {}
class D { public function __construct(public string $n) {} public function __destruct() { echo "[gone {$this->n}]"; } }

function hot() { $sum = 0; for ($i = 0; $i < 300; $i++) { new Counter('x'); $sum += Counter::made(); } return $sum; }
echo hot(), ' ', Counter::$made, "\n";

function mixed_classes() { for ($i = 0; $i < 200; $i++) { new Redeclares; new Shares; new Counter; } return [Counter::made(), Shares::made(), Redeclares::made()]; }
echo implode(' ', mixed_classes()), "\n";

function single() { $same = 0; for ($i = 0; $i < 200; $i++) { if (Counter::get() === Counter::get()) { $same++; } if ($i % 50 === 49) { Counter::forget(); } } return $same; }
echo single(), ' ', Counter::get()->label, "\n";

function values() { $out = []; foreach ([1, 2.5, 'text', null, true, [1, 2], new Counter('v')] as $v) { for ($i = 0; $i < 100; $i++) { Counter::setAny($v); $r = Counter::any(); } $out[] = get_debug_type($r); } return $out; }
echo implode(' ', values()), "\n";

function floats() { $r = null; for ($i = 0; $i < 200; $i++) { $r = Counter::setRatio($i); } return [$r, Counter::ratio()]; }
var_dump(floats());

function late($set) { $seen = 0; for ($i = 0; $i < 100; $i++) { if ($set && $i === 60) { Counter::setLater(7); } if (Counter::isLater()) { $seen += Counter::later(); } } return $seen; }
echo late(false), ' ', late(true), "\n";

function steps() { for ($i = 0; $i < 100; $i++) { $s = Counter::steps(); } return $s; }
echo steps(), "\n";

function overflow() { Counter::$made = PHP_INT_MAX - 3; try { for ($i = 0; $i < 10; $i++) { new Counter; } } catch (Error $e) { return get_class($e) . ': ' . $e->getMessage() . ' at ' . $i; } }
echo overflow(), ' ', Counter::$made, "\n";
Counter::$made = 0;

function wrong() { $bad = 0; for ($i = 0; $i < 100; $i++) { try { Counter::setLater($i === 90 ? 'no' : $i); } catch (TypeError $e) { $bad++; $m = $e->getMessage(); } } return "$bad $m " . Counter::later(); }
echo wrong(), "\n";

// A reference to the property, before and while the loop runs.
function shared() { $ref = &Counter::$made; for ($i = 0; $i < 100; $i++) { new Counter; if ($i === 50) { $ref = 1000; } } return "$ref " . Counter::made(); }
echo shared(), "\n";
function typed_reference() { $ref = &Counter::$later; for ($i = 0; $i < 80; $i++) { Counter::setLater($i); } try { $ref = 'x'; } catch (TypeError $e) { echo $e->getMessage(), "\n"; } return $ref; }
echo typed_reference(), "\n";

// The old value goes when the new one is stored.
function replaced() { for ($i = 0; $i < 70; $i++) { Counter::setAny($i); } for ($i = 0; $i < 3; $i++) { Counter::setAny(new D("d$i")); echo "set$i "; } Counter::setAny(null); echo "end\n"; }
replaced();

function lists() { for ($i = 0; $i < 100; $i++) { $n = Counter::push($i); } $copy = Counter::$list; $copy[] = 'more'; return $n . ' ' . count(Counter::$list) . ' ' . count($copy); }
echo lists(), "\n";

// A closure bound to another class.
$f = function () { return static::$made . '/' . self::$made; };
$own = Closure::bind($f, null, Counter::class); $other = Closure::bind($f, null, Redeclares::class);
function closures($a, $b) { for ($i = 0; $i < 100; $i++) { $x = $a(); $y = $b(); } return "$x $y"; }
echo closures($own, $other), "\n";

function ids() { $a = new Counter; $b = new Counter; Counter::setAny($a); unset($a); $c = new Counter; Counter::setAny(null); $d = new Counter; return spl_object_id($d) - spl_object_id($b) . ' ' . spl_object_id($c) - spl_object_id($b); }
for ($i = 0; $i < 100; $i++) { $r = ids(); }
echo $r, "\n";

class Hidden { private static int $n = 5; public static function n() { return self::$n; } }
function denied() { $k = 0; for ($i = 0; $i < 100; $i++) { $k += Hidden::n(); } try { return Hidden::$n; } catch (Error $e) { return $k . ' ' . $e->getMessage(); } }
echo denied(), "\n";

// The id of a freed object is the next one's, whoever freed it.
class Slot { public static $kept; public $v = 1; }
function reused() { $out = ''; for ($i = 0; $i < 120; $i++) { $a = new Slot; Slot::$kept = $a; $a = null; new Slot; $b = new Slot; Slot::$kept = $b; $c = new Slot; $d = new Slot; $out = spl_object_id($d) - spl_object_id($b) . ' ' . spl_object_id($c) - spl_object_id($b); $b = $c = $d = null; } Slot::$kept = null; return $out; }
echo reused(), "\n";

trait Counts { private static int $count = 0; public static function hit(): int { return ++self::$count; } public static function late(): int { return static::$count += 2; } }
class One { use Counts; } class Two { use Counts; }
function traits() { for ($i = 0; $i < 100; $i++) { $a = One::hit(); $b = Two::hit(); if ($i % 2) { $b = Two::late(); } } return "$a $b"; }
echo traits(), "\n";

class Guarded { public private(set) static int $n = 1; public static ?Guarded $self = null; public static function up() { self::$n++; return self::$n; } public static function own(?Guarded $g) { self::$self = $g; return self::$self; } }
function guarded() { for ($i = 0; $i < 100; $i++) { $n = Guarded::up(); $g = Guarded::own($i % 2 ? new Guarded : null); } try { Guarded::$n = 5; } catch (Error $e) { return "$n " . get_debug_type($g) . ' ' . $e->getMessage(); } }
echo guarded(), "\n";

// With a destructor due elsewhere, and in the property itself.
function while_due() { $d = new D('due'); for ($i = 0; $i < 100; $i++) { Counter::setAny([$i]); new Counter; } Counter::setAny([new D('inside')]); echo 'set '; for ($i = 0; $i < 3; $i++) { Counter::setAny($i); echo $i; } echo ' ', Counter::any(), "\n"; }
while_due(); echo "\n";

class Low { public static $n = 1; public static function n() { return static::$n; } public static function add() { static::$n++; } }
class High extends Low { public static $n = 10; }
function both() { $s = 0; for ($i = 0; $i < 100; $i++) { Low::add(); High::add(); $s += Low::n() + High::n(); } return $s . ' ' . Low::$n . ' ' . High::$n; }
echo both(), "\n";
function text() { Counter::setAny('a'); for ($i = 0; $i < 5; $i++) { $x = Counter::any(); $x++; Counter::setAny($x); } Low::$n = 'Az'; for ($i = 0; $i < 3; $i++) { Low::add(); } Low::$n .= '!'; return Counter::any() . ' ' . Low::n(); }
echo text(), "\n";
class NullStep { public static $n = null; public static function up() { self::$n++; } public static function down() { self::$n--; } }
function nulls() { NullStep::down(); var_dump(NullStep::$n); for ($i = 0; $i < 90; $i++) { NullStep::up(); } return NullStep::$n; }
var_dump(nulls());
?>
--EXPECT--
45150 300
700 700 300
200 one
int float string null bool array Counter
array(2) {
  [0]=>
  float(199)
  [1]=>
  float(199)
}
0 280
706 708 708 706
TypeError: Cannot increment property Counter::$made of type int past its maximal value at 3 9223372036854775807
1 Cannot assign string to property Counter::$later of type int 99
1049 1049
Cannot assign string to reference held by property Counter::$later of type int
79
set0 [gone d0]set1 [gone d1]set2 [gone d2]end
100 100 101
1049/1049 300/300
-2 -1
500 Cannot access private property Hidden::$n
1 -1
100 200
101 Guarded Cannot modify private(set) property Guarded::$n from global scope
set [gone inside]012 2
[gone due]
11200 101 110
f Bc!
NULL
int(90)
