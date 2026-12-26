--TEST--
A closure bound to objects of unrelated classes finds each one's own property
--FILE--
<?php
set_error_handler(function ($level, $message) { echo "[$message]"; return true; });
function short($v) { return str_replace(["\0", 'array'], ['~', ''], preg_replace(['/\s+/', '/#\d+/'], [' ', ''], var_export($v, true))); }
function state($o) { $r = []; foreach ((array) $o as $k => $v) $r[] = str_replace("\0", '~', $k) . '=' . json_encode($v); return implode(' ', $r); }
function attempt($do, $o) { try { echo short($do()); } catch (Throwable $e) { echo $e::class, ': ', $e->getMessage(); } echo ' | ', state($o), "\n"; }
class Base { public $a = 'Base.a'; protected int $n = 1; private $q = 'Base.q'; protected array $l = ['k' => 'Base.l']; }
class Sub extends Base { public $more = 'Sub.more'; }
class Unrelated { public $x = 'x0'; public string $y = 'y1'; public ?float $z = 1.5; public $w = ['k' => 'w3']; }
class Swapped { public $l = ['k' => 'Swapped.l']; public $q = 'Swapped.q'; public string $n = 'nn'; public $a = 'Swapped.a'; }
class Hidden { private $a = 'Hidden.a'; protected $n = 3; private $l = []; public $q; }
#[AllowDynamicProperties] class Open { public $o = 'o0'; public $p = 2; }
class Few { public $only = 'only'; }
class First {
    static function read() { return function () { return $this->a; }; }
    static function coalesce() { return function () { return $this->a ?? 'none'; }; }
    static function write() { return function () { $this->a = 'w'; return 1; }; }
    static function type() { return function () { $this->n = 'text'; return 1; }; }
    static function inc() { return function () { return $this->n++; }; }
    static function add() { return function () { return $this->n += 5; }; }
    static function quietdim() { return function () { return $this->l['k'] ?? 'nokey'; }; }
    static function append() { return function () { $this->l[] = 1; return 1; }; }
    static function unset() { return function () { unset($this->a); return 1; }; }
    static function private() { return function () { return $this->q; }; }
}
class Then {
    static function read() { return function () { return $this->a; }; }
    static function coalesce() { return function () { return $this->a ?? 'none'; }; }
    static function write() { return function () { $this->a = 'w'; return 1; }; }
    static function type() { return function () { $this->n = 'text'; return 1; }; }
    static function inc() { return function () { return $this->n++; }; }
    static function add() { return function () { return $this->n += 5; }; }
    static function quietdim() { return function () { return $this->l['k'] ?? 'nokey'; }; }
    static function append() { return function () { $this->l[] = 1; return 1; }; }
    static function unset() { return function () { unset($this->a); return 1; }; }
    static function private() { return function () { return $this->q; }; }
}
foreach (['read', 'coalesce', 'write', 'type', 'inc', 'add', 'quietdim', 'append', 'unset', 'private'] as $op) foreach (['First' => ['Base', 'Sub'], 'Then' => []] as $maker => $before) {
    // One body for every object: the first of them decides what it looked up.
    $body = $maker::$op();
    foreach ($before as $class) for ($i = 0; $i < 3; $i++) { $o = new $class; ob_start(); attempt(Closure::bind($body, $o, Base::class), $o); ob_end_clean(); }
    foreach (['Unrelated', 'Swapped', 'Hidden', 'Open', 'Base', 'Sub'] as $class) {
        $o = new $class;
        echo "$op $class", $before ? ' after Base' : '', ': ';
        attempt(Closure::bind($body, $o, Base::class), $o);
    }
}
--EXPECT--
read Unrelated after Base: [Undefined property: Unrelated::$a]NULL | x="x0" y="y1" z=1.5 w={"k":"w3"}
read Swapped after Base: 'Swapped.a' | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
read Hidden after Base: Error: Cannot access private property Hidden::$a | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
read Open after Base: [Undefined property: Open::$a]NULL | o="o0" p=2
read Base after Base: 'Base.a' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
read Sub after Base: 'Base.a' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
read Unrelated: [Undefined property: Unrelated::$a]NULL | x="x0" y="y1" z=1.5 w={"k":"w3"}
read Swapped: 'Swapped.a' | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
read Hidden: Error: Cannot access private property Hidden::$a | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
read Open: [Undefined property: Open::$a]NULL | o="o0" p=2
read Base: 'Base.a' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
read Sub: 'Base.a' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
coalesce Unrelated after Base: 'none' | x="x0" y="y1" z=1.5 w={"k":"w3"}
coalesce Swapped after Base: 'Swapped.a' | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
coalesce Hidden after Base: 'none' | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
coalesce Open after Base: 'none' | o="o0" p=2
coalesce Base after Base: 'Base.a' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
coalesce Sub after Base: 'Base.a' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
coalesce Unrelated: 'none' | x="x0" y="y1" z=1.5 w={"k":"w3"}
coalesce Swapped: 'Swapped.a' | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
coalesce Hidden: 'none' | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
coalesce Open: 'none' | o="o0" p=2
coalesce Base: 'Base.a' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
coalesce Sub: 'Base.a' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
write Unrelated after Base: [Creation of dynamic property Unrelated::$a is deprecated]1 | x="x0" y="y1" z=1.5 w={"k":"w3"} a="w"
write Swapped after Base: 1 | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="w"
write Hidden after Base: Error: Cannot access private property Hidden::$a | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
write Open after Base: 1 | o="o0" p=2 a="w"
write Base after Base: 1 | a="w" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
write Sub after Base: 1 | a="w" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
write Unrelated: [Creation of dynamic property Unrelated::$a is deprecated]1 | x="x0" y="y1" z=1.5 w={"k":"w3"} a="w"
write Swapped: 1 | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="w"
write Hidden: Error: Cannot access private property Hidden::$a | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
write Open: 1 | o="o0" p=2 a="w"
write Base: 1 | a="w" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
write Sub: 1 | a="w" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
type Unrelated after Base: [Creation of dynamic property Unrelated::$n is deprecated]1 | x="x0" y="y1" z=1.5 w={"k":"w3"} n="text"
type Swapped after Base: 1 | l={"k":"Swapped.l"} q="Swapped.q" n="text" a="Swapped.a"
type Hidden after Base: Error: Cannot access protected property Hidden::$n | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
type Open after Base: 1 | o="o0" p=2 n="text"
type Base after Base: TypeError: Cannot assign string to property Base::$n of type int | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
type Sub after Base: TypeError: Cannot assign string to property Base::$n of type int | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
type Unrelated: [Creation of dynamic property Unrelated::$n is deprecated]1 | x="x0" y="y1" z=1.5 w={"k":"w3"} n="text"
type Swapped: 1 | l={"k":"Swapped.l"} q="Swapped.q" n="text" a="Swapped.a"
type Hidden: Error: Cannot access protected property Hidden::$n | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
type Open: 1 | o="o0" p=2 n="text"
type Base: TypeError: Cannot assign string to property Base::$n of type int | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
type Sub: TypeError: Cannot assign string to property Base::$n of type int | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
inc Unrelated after Base: [Creation of dynamic property Unrelated::$n is deprecated][Undefined property: Unrelated::$n]NULL | x="x0" y="y1" z=1.5 w={"k":"w3"} n=1
inc Swapped after Base: [Increment on non-numeric string is deprecated, use str_increment() instead]'nn' | l={"k":"Swapped.l"} q="Swapped.q" n="no" a="Swapped.a"
inc Hidden after Base: Error: Cannot access protected property Hidden::$n | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
inc Open after Base: [Undefined property: Open::$n]NULL | o="o0" p=2 n=1
inc Base after Base: 1 | a="Base.a" ~*~n=2 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
inc Sub after Base: 1 | a="Base.a" ~*~n=2 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
inc Unrelated: [Creation of dynamic property Unrelated::$n is deprecated][Undefined property: Unrelated::$n]NULL | x="x0" y="y1" z=1.5 w={"k":"w3"} n=1
inc Swapped: [Increment on non-numeric string is deprecated, use str_increment() instead]'nn' | l={"k":"Swapped.l"} q="Swapped.q" n="no" a="Swapped.a"
inc Hidden: Error: Cannot access protected property Hidden::$n | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
inc Open: [Undefined property: Open::$n]NULL | o="o0" p=2 n=1
inc Base: 1 | a="Base.a" ~*~n=2 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
inc Sub: 1 | a="Base.a" ~*~n=2 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
add Unrelated after Base: [Creation of dynamic property Unrelated::$n is deprecated][Undefined property: Unrelated::$n]5 | x="x0" y="y1" z=1.5 w={"k":"w3"} n=5
add Swapped after Base: TypeError: Unsupported operand types: string + int | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
add Hidden after Base: Error: Cannot access protected property Hidden::$n | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
add Open after Base: [Undefined property: Open::$n]5 | o="o0" p=2 n=5
add Base after Base: 6 | a="Base.a" ~*~n=6 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
add Sub after Base: 6 | a="Base.a" ~*~n=6 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
add Unrelated: [Creation of dynamic property Unrelated::$n is deprecated][Undefined property: Unrelated::$n]5 | x="x0" y="y1" z=1.5 w={"k":"w3"} n=5
add Swapped: TypeError: Unsupported operand types: string + int | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
add Hidden: Error: Cannot access protected property Hidden::$n | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
add Open: [Undefined property: Open::$n]5 | o="o0" p=2 n=5
add Base: 6 | a="Base.a" ~*~n=6 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
add Sub: 6 | a="Base.a" ~*~n=6 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
quietdim Unrelated after Base: 'nokey' | x="x0" y="y1" z=1.5 w={"k":"w3"}
quietdim Swapped after Base: 'Swapped.l' | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
quietdim Hidden after Base: 'nokey' | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
quietdim Open after Base: 'nokey' | o="o0" p=2
quietdim Base after Base: 'Base.l' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
quietdim Sub after Base: 'Base.l' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
quietdim Unrelated: 'nokey' | x="x0" y="y1" z=1.5 w={"k":"w3"}
quietdim Swapped: 'Swapped.l' | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
quietdim Hidden: 'nokey' | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
quietdim Open: 'nokey' | o="o0" p=2
quietdim Base: 'Base.l' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
quietdim Sub: 'Base.l' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
append Unrelated after Base: [Creation of dynamic property Unrelated::$l is deprecated]1 | x="x0" y="y1" z=1.5 w={"k":"w3"} l=[1]
append Swapped after Base: 1 | l={"k":"Swapped.l","0":1} q="Swapped.q" n="nn" a="Swapped.a"
append Hidden after Base: Error: Cannot access private property Hidden::$l | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
append Open after Base: 1 | o="o0" p=2 l=[1]
append Base after Base: 1 | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l","0":1}
append Sub after Base: 1 | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l","0":1} more="Sub.more"
append Unrelated: [Creation of dynamic property Unrelated::$l is deprecated]1 | x="x0" y="y1" z=1.5 w={"k":"w3"} l=[1]
append Swapped: 1 | l={"k":"Swapped.l","0":1} q="Swapped.q" n="nn" a="Swapped.a"
append Hidden: Error: Cannot access private property Hidden::$l | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
append Open: 1 | o="o0" p=2 l=[1]
append Base: 1 | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l","0":1}
append Sub: 1 | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l","0":1} more="Sub.more"
unset Unrelated after Base: 1 | x="x0" y="y1" z=1.5 w={"k":"w3"}
unset Swapped after Base: 1 | l={"k":"Swapped.l"} q="Swapped.q" n="nn"
unset Hidden after Base: Error: Cannot access private property Hidden::$a | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
unset Open after Base: 1 | o="o0" p=2
unset Base after Base: 1 | ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
unset Sub after Base: 1 | ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
unset Unrelated: 1 | x="x0" y="y1" z=1.5 w={"k":"w3"}
unset Swapped: 1 | l={"k":"Swapped.l"} q="Swapped.q" n="nn"
unset Hidden: Error: Cannot access private property Hidden::$a | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
unset Open: 1 | o="o0" p=2
unset Base: 1 | ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
unset Sub: 1 | ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
private Unrelated after Base: [Undefined property: Unrelated::$q]NULL | x="x0" y="y1" z=1.5 w={"k":"w3"}
private Swapped after Base: 'Swapped.q' | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
private Hidden after Base: NULL | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
private Open after Base: [Undefined property: Open::$q]NULL | o="o0" p=2
private Base after Base: 'Base.q' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
private Sub after Base: 'Base.q' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
private Unrelated: [Undefined property: Unrelated::$q]NULL | x="x0" y="y1" z=1.5 w={"k":"w3"}
private Swapped: 'Swapped.q' | l={"k":"Swapped.l"} q="Swapped.q" n="nn" a="Swapped.a"
private Hidden: NULL | ~Hidden~a="Hidden.a" ~*~n=3 ~Hidden~l=[] q=null
private Open: [Undefined property: Open::$q]NULL | o="o0" p=2
private Base: 'Base.q' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"}
private Sub: 'Base.q' | a="Base.a" ~*~n=1 ~Base~q="Base.q" ~*~l={"k":"Base.l"} more="Sub.more"
