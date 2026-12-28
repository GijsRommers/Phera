--TEST--
A DateInterval subclass's own properties are ordinary ones, next to the fields built-in code keeps
--FILE--
<?php
// Built-in code answers for y, m, d, h, i, s, f, invert and days of a
// DateInterval. Everything else that a subclass declares is an ordinary
// property. Every site runs several times, with several classes in turn.
set_error_handler(function ($level, $message) { echo "[$level] $message\n"; return true; });
function show(string $label, callable $call): void {
    echo $label, ': ';
    try { var_dump($call()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
}
class Plain { public $note = 'plain'; public int $count = 1; public $y = 'own y'; }
class Span extends DateInterval {
    public $note = 'span';
    public int $count = 1;
    protected ?Span $next = null;
    private array $steps = ['a' => ['b' => 1]];
    public string $late;
    public float $ratio = 0.5;
    public ?DateTimeInterface $start = null;
    public readonly int $once;
    public static $shared = 'static';
    public function next() { return $this->next; }
    public function link(Span $next) { $this->next = $next; return $this; }
    public function step($a, $b) { return $this->steps[$a][$b] ?? 'none'; }
    public function push($value) { $this->steps[] = $value; $this->steps['a']['b']++; return count($this->steps); }
    public function once($value) { $this->once = $value; return $this->once; }
    public function total() { return $this->y * 12 + $this->m + $this->count; }
    public function bump() { $this->count++; $this->count += 2; ++$this->y; $this->y += 2; return [$this->count, $this->y]; }
}
class Longer extends Span { private $note2 = 'longer'; public $extra = 'extra'; private $steps = 'mine'; public function mine() { return $this->steps; } }

echo "--- reads and writes\n";
$objects = [new Span('P1Y2M3DT4H5M6S'), new Plain, new Longer('P3Y'), new Span('P1Y2M')];
for ($round = 0; $round < 3; $round++) {
    foreach ($objects as $object) {
        $object->note = $object->note . $round;
        $object->count = $object->count + 1;
        echo $object->note, ' ', $object->count, ' ', $object->y, "\n";
    }
    [$span, , $longer] = $objects;
    echo $span->total(), ' ', $span->step('a', 'b'), ' ', $span->step('x', 'y'), ' ', $longer->mine(), ' ', $longer->step('a', 'b'), "\n";
    echo $span->push($round), ' ', json_encode($span->bump()), "\n";
    var_dump($span->next() === null, $span->link($longer)->next() === $longer, $longer->extra);
}
echo "--- types\n";
$span = new Span('P1D');
foreach (['5', 'five', 1.5, null, 7, true] as $value) {
    show('int ' . json_encode($value), function () use ($span, $value) { $span->count = $value; return $span->count; });
    show('float ' . json_encode($value), function () use ($span, $value) { $span->ratio = $value; return $span->ratio; });
    show('day ' . json_encode($value), function () use ($span, $value) { $span->d = $value; return $span->d; });
    show('class ' . json_encode($value), function () use ($span, $value) { $span->start = $value; return $span->start; });
}
show('object', function () use ($span) { $span->start = new DateTime('2025-01-01 UTC'); return $span->start->format('c'); });
show('increment', function () use ($span) { $span->count = PHP_INT_MAX; $span->count++; });
echo "--- uninitialized\n";
for ($round = 0; $round < 3; $round++) {
    $span = new Span('P1D');
    show('read', fn() => $span->late);
    show('quiet', fn() => [$span->late ?? 'default', isset($span->late), empty($span->late)]);
    show('append', function () use ($span) { $span->late .= 'x'; });
    show('write', function () use ($span) { $span->late = 'now'; return $span->late; });
    show('again', fn() => [$span->late ?? 'default', isset($span->late), empty($span->late)]);
    show('once', fn() => $span->once(4));
    show('twice', fn() => $span->once(5));
    show('outside', function () use ($span) { $span->once = 6; });
}
echo "--- visibility\n";
for ($round = 0; $round < 2; $round++) {
    foreach (['next', 'steps', 'nothing'] as $name) {
        show("read $name", fn() => $span->$name);
        show("quiet $name", fn() => [$span->$name ?? 'default', isset($span->$name)]);
        show("write $name", function () use ($span, $name) { $span->$name = []; });
    }
    show('named read', fn() => $span->next);
    show('named private', fn() => $span->steps);
    show('named write', function () use ($span) { $span->next = null; });
    show('static', fn() => $span->shared);
}
echo "--- isset, empty, unset\n";
foreach ([new Span('P0Y2M'), new Longer('P1Y')] as $span) {
    for ($round = 0; $round < 2; $round++) {
        show('declared', fn() => [isset($span->note), empty($span->note), $span->note ?? 'default']);
        show('fields', fn() => [isset($span->y), empty($span->y), isset($span->m), empty($span->m), isset($span->days), empty($span->days), $span->days ?? 'default', $span->y ?? 'default']);
        unset($span->note);
        show('unset', fn() => [isset($span->note), empty($span->note), $span->note ?? 'default']);
        show('unset read', fn() => $span->note);
        $span->note = 'back';
        show('set again', fn() => $span->note);
    }
    unset($span->count);
    show('unset typed', fn() => $span->count);
    show('typed again', function () use ($span) { $span->count = '9'; return $span->count; });
    unset($span->y);
    show('unset field', fn() => [$span->y, isset($span->y)]);
    $span->y = 8;
    show('field again', fn() => $span->y);
}
echo "--- references\n";
$span = new Span('P1Y2M');
for ($round = 0; $round < 2; $round++) {
    $note = &$span->note; $note = "ref$round"; show('declared', fn() => $span->note);
    $span->note = "direct$round"; show('through', fn() => $note);
    unset($note);
    show('field', function () use ($span) { $year = &$span->y; $year = 40; return [$year, $span->y]; });
    show('bind field', function () use ($span) { $value = 3; $span->m = &$value; return $span->m; });
    show('bind', function () use ($span) { $value = 'bound'; $span->note = &$value; $value = 'later'; return $span->note; });
    (function (&$argument) { $argument .= '!'; })($span->note);
    show('argument', fn() => $span->note);
}
echo "--- fields under the names of declared properties\n";
class Shadow extends DateInterval {
    public $y = 'declared'; public $days = 'declared days'; public $f = 1; public $from_string = 'declared string'; public $other = 'other';
    public function read() { return [$this->y, $this->days, $this->f, $this->from_string, $this->other]; }
    public function write($value) { $this->y = $value; $this->days = $value; $this->other = $value; return $this->read(); }
}
foreach ([new Shadow('P4Y'), new Shadow('P5Y')] as $shadow) {
    for ($round = 0; $round < 3; $round++) {
        show('read', fn() => json_encode($shadow->read()));
        show('outside', fn() => json_encode([$shadow->y, $shadow->days, $shadow->f, $shadow->other]));
        show('write', fn() => json_encode($shadow->write("$round")));
    }
    var_dump($shadow);
}
echo "--- dynamic properties\n";
#[AllowDynamicProperties] class Open extends DateInterval { public $declared = 1; }
class Closed extends DateInterval { public $declared = 1; }
foreach ([new Open('P1D'), new Closed('P1D'), new DateInterval('P1D')] as $object) {
    for ($round = 0; $round < 2; $round++) {
        show('missing', fn() => $object->extra);
        show('quiet', fn() => $object->extra ?? 'default');
        show('write', function () use ($object, $round) { $object->extra = $round; return $object->extra; });
        show('declared', function () use ($object) { $object->declared = 2; return $object->declared; });
        unset($object->extra, $object->declared);
        show('days', function () use ($object, $round) { $object->days = $round; return [$object->days, isset($object->days)]; });
    }
    show('listing', fn() => json_encode(get_object_vars($object)));
}
echo "--- magic\n";
class Magic extends DateInterval {
    public $real = 'real'; private $hidden = 'hidden';
    public function __get($name) { echo "get $name\n"; return "magic $name"; }
    public function __set($name, $value) { echo "set $name\n"; }
    public function __isset($name) { echo "isset $name\n"; return true; }
    public function __unset($name) { echo "unset $name\n"; }
}
$magic = new Magic('P2Y');
for ($round = 0; $round < 3; $round++) {
    show('names', fn() => [$magic->real, $magic->hidden, $magic->y, $magic->years]);
    show('quiet', fn() => [$magic->real ?? 1, $magic->hidden ?? 2, $magic->y ?? 3, $magic->years ?? 4]);
    $magic->real = "real$round"; $magic->hidden = 1; $magic->y = 7; $magic->years = 9;
    unset($magic->real, $magic->hidden);
    show('unset', fn() => $magic->real);
    $magic->real = 'after';
    show('after', fn() => $magic->real);
}
echo "--- hooks\n";
class Hooked extends DateInterval {
    public int $twice { get => $this->y * 2; set(int $value) { $this->y = intdiv($value, 2); } }
    public string $label = 'x' { set => strtoupper($value); }
    public string $loud { get => $this->label . '!'; }
    public private(set) int $guarded = 1;
    public function guard($value) { $this->guarded = $value; return $this->guarded; }
}
$hooked = new Hooked('P3Y');
for ($round = 0; $round < 3; $round++) {
    show('hooks', function () use ($hooked, $round) { $hooked->twice = 10 + 2 * $round; $hooked->label = "label$round"; return [$hooked->twice, $hooked->y, $hooked->label, $hooked->loud, isset($hooked->loud)]; });
    show('virtual', function () use ($hooked) { $hooked->loud = 'no'; });
    show('guarded', fn() => $hooked->guard($round));
    show('outside', function () use ($hooked) { $hooked->guarded = 5; });
}
echo "--- listings and copies\n";
$span = (new Longer('P1Y2M3DT4H5M6S'))->link(new Span('P1D'));
foreach ([$span, $span->next()] as $each) { $each->note = 'listed'; $each->late = 'late'; $each->once(3); }
var_dump($span);
print_r($span);
$text = serialize($span);
echo json_encode($span), "\n", strtr($text, "\0", '~'), "\n";
$back = unserialize($text);
var_dump($back == $span, $back->note, $back->y, $back->next() == $span->next(), $back->mine());
$copy = clone $span; $copy->note = 'copy'; $copy->y = 99;
echo $span->note, ' ', $span->y, ' ', $copy->note, ' ', $copy->y, ' ', $copy->total(), "\n";
echo implode(',', array_keys(get_object_vars($span))), "\n", strtr(implode(',', array_keys((array) $copy)), "\0", '~'), "\n";
foreach ($span as $key => $value) { echo $key, ' '; }
echo "\n";
// Listing an interval exposes its fields as properties. They stay the fields.
$span->y = 5; $span->note = 'after'; echo $span->y, ' ', $span->note, ' ', $span->total(), "\n";
echo "--- lifetime\n";
class Noisy { public function __construct(public $name) {} public function __destruct() { echo "gone {$this->name}\n"; } }
$span = new Span('P1D');
for ($round = 0; $round < 3; $round++) { $span->note = new Noisy($round); echo "assigned $round\n"; }
$span->note = null; echo "cleared\n";
$span->note = new Noisy('last'); unset($span); echo "end\n";
echo "--- lazy and unconstructed\n";
class Late extends Span { public function __construct() {} }
$late = new Late;
show('declared', fn() => [$late->note, $late->count]);
show('field', fn() => $late->y);
show('ghost', function () { $reflector = new ReflectionClass(Span::class); $ghost = $reflector->newLazyGhost(function ($object) { $object->__construct('P9Y'); }); return [$ghost->note, $ghost->y]; });
?>
--EXPECTF--
--- reads and writes
span0 2 1
plain0 2 own y
span0 2 3
span0 2 1
16 1 none mine 1
2 [5,4]
bool(true)
bool(true)
string(5) "extra"
span01 6 4
plain01 3 own y
span01 3 3
span01 3 1
56 2 none mine 1
3 [9,7]
bool(false)
bool(true)
string(5) "extra"
span012 10 7
plain012 4 own y
span012 4 3
span012 4 1
96 3 none mine 1
4 [13,10]
bool(false)
bool(true)
string(5) "extra"
--- types
int "5": int(5)
float "5": float(5)
day "5": int(5)
class "5": TypeError: Cannot assign string to property Span::$start of type ?DateTimeInterface
int "five": TypeError: Cannot assign string to property Span::$count of type int
float "five": TypeError: Cannot assign string to property Span::$ratio of type float
day "five": int(0)
class "five": TypeError: Cannot assign string to property Span::$start of type ?DateTimeInterface
int 1.5: [8192] Implicit conversion from float 1.5 to int loses precision
int(1)
float 1.5: float(1.5)
day 1.5: int(1)
class 1.5: TypeError: Cannot assign float to property Span::$start of type ?DateTimeInterface
int null: TypeError: Cannot assign null to property Span::$count of type int
float null: TypeError: Cannot assign null to property Span::$ratio of type float
day null: int(0)
class null: NULL
int 7: int(7)
float 7: float(7)
day 7: int(7)
class 7: TypeError: Cannot assign int to property Span::$start of type ?DateTimeInterface
int true: int(1)
float true: float(1)
day true: int(1)
class true: TypeError: Cannot assign true to property Span::$start of type ?DateTimeInterface
object: string(25) "2025-01-01T00:00:00+00:00"
increment: TypeError: Cannot increment property Span::$count of type int past its maximal value
--- uninitialized
read: Error: Typed property Span::$late must not be accessed before initialization
quiet: array(3) {
  [0]=>
  string(7) "default"
  [1]=>
  bool(false)
  [2]=>
  bool(true)
}
append: Error: Typed property Span::$late must not be accessed before initialization
write: string(3) "now"
again: array(3) {
  [0]=>
  string(3) "now"
  [1]=>
  bool(true)
  [2]=>
  bool(false)
}
once: int(4)
twice: Error: Cannot modify readonly property Span::$once
outside: Error: Cannot modify readonly property Span::$once
read: Error: Typed property Span::$late must not be accessed before initialization
quiet: array(3) {
  [0]=>
  string(7) "default"
  [1]=>
  bool(false)
  [2]=>
  bool(true)
}
append: Error: Typed property Span::$late must not be accessed before initialization
write: string(3) "now"
again: array(3) {
  [0]=>
  string(3) "now"
  [1]=>
  bool(true)
  [2]=>
  bool(false)
}
once: int(4)
twice: Error: Cannot modify readonly property Span::$once
outside: Error: Cannot modify readonly property Span::$once
read: Error: Typed property Span::$late must not be accessed before initialization
quiet: array(3) {
  [0]=>
  string(7) "default"
  [1]=>
  bool(false)
  [2]=>
  bool(true)
}
append: Error: Typed property Span::$late must not be accessed before initialization
write: string(3) "now"
again: array(3) {
  [0]=>
  string(3) "now"
  [1]=>
  bool(true)
  [2]=>
  bool(false)
}
once: int(4)
twice: Error: Cannot modify readonly property Span::$once
outside: Error: Cannot modify readonly property Span::$once
--- visibility
read next: Error: Cannot access protected property Span::$next
quiet next: array(2) {
  [0]=>
  string(7) "default"
  [1]=>
  bool(false)
}
write next: Error: Cannot access protected property Span::$next
read steps: Error: Cannot access private property Span::$steps
quiet steps: array(2) {
  [0]=>
  string(7) "default"
  [1]=>
  bool(false)
}
write steps: Error: Cannot access private property Span::$steps
read nothing: [2] Undefined property: Span::$nothing
NULL
quiet nothing: array(2) {
  [0]=>
  string(7) "default"
  [1]=>
  bool(false)
}
write nothing: [8192] Creation of dynamic property Span::$nothing is deprecated
NULL
named read: Error: Cannot access protected property Span::$next
named private: Error: Cannot access private property Span::$steps
named write: Error: Cannot access protected property Span::$next
static: [8] Accessing static property Span::$shared as non static
[2] Undefined property: Span::$shared
NULL
read next: Error: Cannot access protected property Span::$next
quiet next: array(2) {
  [0]=>
  string(7) "default"
  [1]=>
  bool(false)
}
write next: Error: Cannot access protected property Span::$next
read steps: Error: Cannot access private property Span::$steps
quiet steps: array(2) {
  [0]=>
  string(7) "default"
  [1]=>
  bool(false)
}
write steps: Error: Cannot access private property Span::$steps
read nothing: array(0) {
}
quiet nothing: array(2) {
  [0]=>
  array(0) {
  }
  [1]=>
  bool(true)
}
write nothing: NULL
named read: Error: Cannot access protected property Span::$next
named private: Error: Cannot access private property Span::$steps
named write: Error: Cannot access protected property Span::$next
static: [8] Accessing static property Span::$shared as non static
[2] Undefined property: Span::$shared
NULL
--- isset, empty, unset
declared: array(3) {
  [0]=>
  bool(true)
  [1]=>
  bool(false)
  [2]=>
  string(4) "span"
}
fields: array(8) {
  [0]=>
  bool(true)
  [1]=>
  bool(true)
  [2]=>
  bool(true)
  [3]=>
  bool(false)
  [4]=>
  bool(true)
  [5]=>
  bool(true)
  [6]=>
  bool(false)
  [7]=>
  int(0)
}
unset: array(3) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
  [2]=>
  string(7) "default"
}
unset read: [2] Undefined property: Span::$note
NULL
set again: string(4) "back"
declared: array(3) {
  [0]=>
  bool(true)
  [1]=>
  bool(false)
  [2]=>
  string(4) "back"
}
fields: array(8) {
  [0]=>
  bool(true)
  [1]=>
  bool(true)
  [2]=>
  bool(true)
  [3]=>
  bool(false)
  [4]=>
  bool(true)
  [5]=>
  bool(true)
  [6]=>
  bool(false)
  [7]=>
  int(0)
}
unset: array(3) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
  [2]=>
  string(7) "default"
}
unset read: [2] Undefined property: Span::$note
NULL
set again: string(4) "back"
unset typed: Error: Typed property Span::$count must not be accessed before initialization
typed again: int(9)
unset field: array(2) {
  [0]=>
  int(0)
  [1]=>
  bool(true)
}
field again: int(8)
declared: array(3) {
  [0]=>
  bool(true)
  [1]=>
  bool(false)
  [2]=>
  string(4) "span"
}
fields: array(8) {
  [0]=>
  bool(true)
  [1]=>
  bool(false)
  [2]=>
  bool(true)
  [3]=>
  bool(true)
  [4]=>
  bool(true)
  [5]=>
  bool(true)
  [6]=>
  bool(false)
  [7]=>
  int(1)
}
unset: array(3) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
  [2]=>
  string(7) "default"
}
unset read: [2] Undefined property: Longer::$note
NULL
set again: string(4) "back"
declared: array(3) {
  [0]=>
  bool(true)
  [1]=>
  bool(false)
  [2]=>
  string(4) "back"
}
fields: array(8) {
  [0]=>
  bool(true)
  [1]=>
  bool(false)
  [2]=>
  bool(true)
  [3]=>
  bool(true)
  [4]=>
  bool(true)
  [5]=>
  bool(true)
  [6]=>
  bool(false)
  [7]=>
  int(1)
}
unset: array(3) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
  [2]=>
  string(7) "default"
}
unset read: [2] Undefined property: Longer::$note
NULL
set again: string(4) "back"
unset typed: Error: Typed property Span::$count must not be accessed before initialization
typed again: int(9)
unset field: array(2) {
  [0]=>
  int(1)
  [1]=>
  bool(true)
}
field again: int(8)
--- references
declared: string(4) "ref0"
through: string(7) "direct0"
field: array(2) {
  [0]=>
  int(40)
  [1]=>
  int(1)
}
bind field: Error: Cannot assign by reference to overloaded object
bind: string(5) "later"
argument: string(6) "later!"
declared: string(4) "ref1"
through: string(7) "direct1"
field: array(2) {
  [0]=>
  int(40)
  [1]=>
  int(1)
}
bind field: Error: Cannot assign by reference to overloaded object
bind: string(5) "later"
argument: string(6) "later!"
--- fields under the names of declared properties
read: string(37) "[4,false,0,"declared string","other"]"
outside: string(19) "[4,false,0,"other"]"
write: string(33) "[0,false,0,"declared string","0"]"
read: string(33) "[0,false,0,"declared string","0"]"
outside: string(15) "[0,false,0,"0"]"
write: string(33) "[1,false,0,"declared string","1"]"
read: string(33) "[1,false,0,"declared string","1"]"
outside: string(15) "[1,false,0,"1"]"
write: string(33) "[2,false,0,"declared string","2"]"
object(Shadow)#%d (11) {
  ["y"]=>
  int(2)
  ["days"]=>
  bool(false)
  ["f"]=>
  float(0)
  ["from_string"]=>
  bool(false)
  ["other"]=>
  string(1) "2"
  ["m"]=>
  int(0)
  ["d"]=>
  int(0)
  ["h"]=>
  int(0)
  ["i"]=>
  int(0)
  ["s"]=>
  int(0)
  ["invert"]=>
  int(0)
}
read: string(37) "[5,false,0,"declared string","other"]"
outside: string(19) "[5,false,0,"other"]"
write: string(33) "[0,false,0,"declared string","0"]"
read: string(33) "[0,false,0,"declared string","0"]"
outside: string(15) "[0,false,0,"0"]"
write: string(33) "[1,false,0,"declared string","1"]"
read: string(33) "[1,false,0,"declared string","1"]"
outside: string(15) "[1,false,0,"1"]"
write: string(33) "[2,false,0,"declared string","2"]"
object(Shadow)#%d (11) {
  ["y"]=>
  int(2)
  ["days"]=>
  bool(false)
  ["f"]=>
  float(0)
  ["from_string"]=>
  bool(false)
  ["other"]=>
  string(1) "2"
  ["m"]=>
  int(0)
  ["d"]=>
  int(0)
  ["h"]=>
  int(0)
  ["i"]=>
  int(0)
  ["s"]=>
  int(0)
  ["invert"]=>
  int(0)
}
--- dynamic properties
missing: [2] Undefined property: Open::$extra
NULL
quiet: string(7) "default"
write: int(0)
declared: int(2)
days: array(2) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
}
missing: [2] Undefined property: Open::$extra
NULL
quiet: string(7) "default"
write: int(1)
declared: int(2)
days: array(2) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
}
listing: string(87) "{"days":false,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"from_string":false}"
missing: [2] Undefined property: Closed::$extra
NULL
quiet: string(7) "default"
write: [8192] Creation of dynamic property Closed::$extra is deprecated
int(0)
declared: int(2)
days: [8192] Creation of dynamic property Closed::$days is deprecated
array(2) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
}
missing: [2] Undefined property: Closed::$extra
NULL
quiet: string(7) "default"
write: [8192] Creation of dynamic property Closed::$extra is deprecated
int(1)
declared: int(2)
days: array(2) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
}
listing: string(87) "{"days":false,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"from_string":false}"
missing: [2] Undefined property: DateInterval::$extra
NULL
quiet: string(7) "default"
write: [8192] Creation of dynamic property DateInterval::$extra is deprecated
int(0)
declared: [8192] Creation of dynamic property DateInterval::$declared is deprecated
int(2)
days: [8192] Creation of dynamic property DateInterval::$days is deprecated
array(2) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
}
missing: [2] Undefined property: DateInterval::$extra
NULL
quiet: string(7) "default"
write: [8192] Creation of dynamic property DateInterval::$extra is deprecated
int(1)
declared: [8192] Creation of dynamic property DateInterval::$declared is deprecated
int(2)
days: array(2) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
}
listing: string(87) "{"days":false,"y":0,"m":0,"d":1,"h":0,"i":0,"s":0,"f":0,"invert":0,"from_string":false}"
--- magic
names: get hidden
get years
array(4) {
  [0]=>
  string(4) "real"
  [1]=>
  string(12) "magic hidden"
  [2]=>
  int(2)
  [3]=>
  string(11) "magic years"
}
quiet: isset hidden
get hidden
isset years
get years
array(4) {
  [0]=>
  string(4) "real"
  [1]=>
  string(12) "magic hidden"
  [2]=>
  int(2)
  [3]=>
  string(11) "magic years"
}
set hidden
set years
unset hidden
unset: get real
string(10) "magic real"
set real
after: get real
string(10) "magic real"
names: get real
get hidden
get years
array(4) {
  [0]=>
  string(10) "magic real"
  [1]=>
  string(12) "magic hidden"
  [2]=>
  int(7)
  [3]=>
  string(11) "magic years"
}
quiet: isset real
get real
isset hidden
get hidden
isset years
get years
array(4) {
  [0]=>
  string(10) "magic real"
  [1]=>
  string(12) "magic hidden"
  [2]=>
  int(7)
  [3]=>
  string(11) "magic years"
}
set real
set hidden
set years
unset real
unset hidden
unset: get real
string(10) "magic real"
set real
after: get real
string(10) "magic real"
names: get real
get hidden
get years
array(4) {
  [0]=>
  string(10) "magic real"
  [1]=>
  string(12) "magic hidden"
  [2]=>
  int(7)
  [3]=>
  string(11) "magic years"
}
quiet: isset real
get real
isset hidden
get hidden
isset years
get years
array(4) {
  [0]=>
  string(10) "magic real"
  [1]=>
  string(12) "magic hidden"
  [2]=>
  int(7)
  [3]=>
  string(11) "magic years"
}
set real
set hidden
set years
unset real
unset hidden
unset: get real
string(10) "magic real"
set real
after: get real
string(10) "magic real"
--- hooks
hooks: array(5) {
  [0]=>
  int(10)
  [1]=>
  int(5)
  [2]=>
  string(6) "LABEL0"
  [3]=>
  string(7) "LABEL0!"
  [4]=>
  bool(true)
}
virtual: Error: Property Hooked::$loud is read-only
guarded: int(0)
outside: Error: Cannot modify private(set) property Hooked::$guarded from global scope
hooks: array(5) {
  [0]=>
  int(12)
  [1]=>
  int(6)
  [2]=>
  string(6) "LABEL1"
  [3]=>
  string(7) "LABEL1!"
  [4]=>
  bool(true)
}
virtual: Error: Property Hooked::$loud is read-only
guarded: int(1)
outside: Error: Cannot modify private(set) property Hooked::$guarded from global scope
hooks: array(5) {
  [0]=>
  int(14)
  [1]=>
  int(7)
  [2]=>
  string(6) "LABEL2"
  [3]=>
  string(7) "LABEL2!"
  [4]=>
  bool(true)
}
virtual: Error: Property Hooked::$loud is read-only
guarded: int(2)
outside: Error: Cannot modify private(set) property Hooked::$guarded from global scope
--- listings and copies
object(Longer)#%d (21) {
  ["note"]=>
  string(6) "listed"
  ["count"]=>
  int(1)
  ["next":protected]=>
  object(Span)#%d (18) {
    ["note"]=>
    string(6) "listed"
    ["count"]=>
    int(1)
    ["next":protected]=>
    NULL
    ["steps":"Span":private]=>
    array(1) {
      ["a"]=>
      array(1) {
        ["b"]=>
        int(1)
      }
    }
    ["late"]=>
    string(4) "late"
    ["ratio"]=>
    float(0.5)
    ["start"]=>
    NULL
    ["once"]=>
    int(3)
    ["y"]=>
    int(0)
    ["m"]=>
    int(0)
    ["d"]=>
    int(1)
    ["h"]=>
    int(0)
    ["i"]=>
    int(0)
    ["s"]=>
    int(0)
    ["f"]=>
    float(0)
    ["invert"]=>
    int(0)
    ["days"]=>
    bool(false)
    ["from_string"]=>
    bool(false)
  }
  ["steps":"Span":private]=>
  array(1) {
    ["a"]=>
    array(1) {
      ["b"]=>
      int(1)
    }
  }
  ["late"]=>
  string(4) "late"
  ["ratio"]=>
  float(0.5)
  ["start"]=>
  NULL
  ["once"]=>
  int(3)
  ["note2":"Longer":private]=>
  string(6) "longer"
  ["extra"]=>
  string(5) "extra"
  ["steps":"Longer":private]=>
  string(4) "mine"
  ["y"]=>
  int(1)
  ["m"]=>
  int(2)
  ["d"]=>
  int(3)
  ["h"]=>
  int(4)
  ["i"]=>
  int(5)
  ["s"]=>
  int(6)
  ["f"]=>
  float(0)
  ["invert"]=>
  int(0)
  ["days"]=>
  bool(false)
  ["from_string"]=>
  bool(false)
}
Longer Object
(
    [note] => listed
    [count] => 1
    [next:protected] => Span Object
        (
            [note] => listed
            [count] => 1
            [next:protected] => 
            [steps:Span:private] => Array
                (
                    [a] => Array
                        (
                            [b] => 1
                        )

                )

            [late] => late
            [ratio] => 0.5
            [start] => 
            [once] => 3
            [y] => 0
            [m] => 0
            [d] => 1
            [h] => 0
            [i] => 0
            [s] => 0
            [f] => 0
            [invert] => 0
            [days] => 
            [from_string] => 
        )

    [steps:Span:private] => Array
        (
            [a] => Array
                (
                    [b] => 1
                )

        )

    [late] => late
    [ratio] => 0.5
    [start] => 
    [once] => 3
    [note2:Longer:private] => longer
    [extra] => extra
    [steps:Longer:private] => mine
    [y] => 1
    [m] => 2
    [d] => 3
    [h] => 4
    [i] => 5
    [s] => 6
    [f] => 0
    [invert] => 0
    [days] => 
    [from_string] => 
)
{"note":"listed","count":1,"late":"late","ratio":0.5,"start":null,"once":3,"extra":"extra","y":1,"m":2,"d":3,"h":4,"i":5,"s":6,"f":0,"invert":0,"days":false,"from_string":false}
O:6:"Longer":21:{s:1:"y";i:1;s:1:"m";i:2;s:1:"d";i:3;s:1:"h";i:4;s:1:"i";i:5;s:1:"s";i:6;s:1:"f";d:0;s:6:"invert";i:0;s:4:"days";b:0;s:11:"from_string";b:0;s:4:"note";s:6:"listed";s:5:"count";i:1;s:7:"~*~next";O:4:"Span":18:{s:1:"y";i:0;s:1:"m";i:0;s:1:"d";i:1;s:1:"h";i:0;s:1:"i";i:0;s:1:"s";i:0;s:1:"f";d:0;s:6:"invert";i:0;s:4:"days";b:0;s:11:"from_string";b:0;s:4:"note";s:6:"listed";s:5:"count";i:1;s:7:"~*~next";N;s:11:"~Span~steps";a:1:{s:1:"a";a:1:{s:1:"b";i:1;}}s:4:"late";s:4:"late";s:5:"ratio";d:0.5;s:5:"start";N;s:4:"once";i:3;}s:11:"~Span~steps";a:1:{s:1:"a";a:1:{s:1:"b";i:1;}}s:4:"late";s:4:"late";s:5:"ratio";d:0.5;s:5:"start";N;s:4:"once";i:3;s:13:"~Longer~note2";s:6:"longer";s:5:"extra";s:5:"extra";s:13:"~Longer~steps";s:4:"mine";}
[2] Cannot compare DateInterval objects
[2] Cannot compare DateInterval objects
bool(false)
string(6) "listed"
int(1)
bool(false)
string(4) "mine"
listed 1 copy 99 1191
note,count,late,ratio,start,once,extra,y,m,d,h,i,s,f,invert,days,from_string
note,count,~*~next,~Span~steps,late,ratio,start,once,~Longer~note2,extra,~Longer~steps,y,m,d,h,i,s,f,invert,days,from_string
note count late ratio start once extra y m d h i s f invert days from_string 
5 after 63
--- lifetime
assigned 0
gone 0
assigned 1
gone 1
assigned 2
gone 2
cleared
gone last
end
--- lazy and unconstructed
declared: array(2) {
  [0]=>
  string(4) "span"
  [1]=>
  int(1)
}
field: [2] Undefined property: Late::$y
NULL
ghost: Error: Cannot make instance of internal class lazy: Span inherits internal class DateInterval
