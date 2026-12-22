--TEST--
Property and method sites: writes from a local, alternating receivers, arguments and returns
--FILE--
<?php
set_error_handler(function ($no, $message) { echo "[", $message, "]\n"; return true; });

final class Loud {
    public function __construct(public string $name) {}
    public function __destruct() { echo "~", $this->name, " "; }
}

// Writes of a local through one site: every type, used and unused results.
class Box {
    public $any = null;
    public int $int = 0;
    public float $float = 0.0;
    public ?string $text = null;
    public ?Loud $loud = null;
    public int|string $either = 0;
    public function any($v) { $this->any = $v; }
    public function anyUsed($v) { return $this->any = $v; }
    public function int($v) { $this->int = $v; }
    public function intUsed($v) { return $this->int = $v; }
    public function float($v) { $this->float = $v; }
    public function floatUsed($v) { return $this->float = $v; }
    public function text(?string $v) { $this->text = $v; return $this; }
    public function loud(?Loud $v) { $this->loud = $v; return $this; }
    public function either($v) { return $this->either = $v; }
    public function undefined() { $this->any = $missing; return $this->any; }
    public function chain($v) { $a = $this->any = $v; return [$a, $this->any]; }
}
$box = new Box;
foreach ([1, 2.5, true, false, null, "s", [1, 2], 0.0, -0.0, NAN, PHP_INT_MIN] as $v) {
    $box->any($v); var_dump($box->any);
    var_dump($box->anyUsed($v));
    var_dump($box->chain($v)[0]);
}
for ($i = 0; $i < 3; $i++) {
    $box->int($i); $box->float($i); var_dump($box->int, $box->float, $box->intUsed($i + 1), $box->floatUsed($i + 1), $box->floatUsed(1.5), $box->either($i), $box->either("t$i"));
    var_dump($box->intUsed("12"), $box->floatUsed("1.25"), $box->intUsed(3.0), $box->intUsed(true));
    try { $box->int("abc"); } catch (TypeError $e) { echo $e->getMessage(), " ", $box->int, "\n"; }
    try { $box->float([]); } catch (TypeError $e) { echo $e->getMessage(), " ", $box->float, "\n"; }
    var_dump($box->undefined());
}

// The value a write replaces is destroyed after the write.
class Watch {
    public $held;
    public ?Watcher $typed = null;
    public function hold($v) { $this->held = $v; echo "after "; }
    public function type($v) { $this->typed = $v; echo "after "; }
}
class Watcher {
    public function __construct(public $id, public Watch $watch) {}
    public function __destruct() {
        $now = $this->watch->held ?? $this->watch->typed;
        echo "~", $this->id, " sees ", is_object($now) ? $now->id : var_export($now, true), " ";
    }
}
$watch = new Watch;
for ($i = 0; $i < 3; $i++) $watch->hold(new Watcher($i, $watch));
$watch->hold(7);
for ($i = 0; $i < 3; $i++) { $watch->held = null; $watch->type(new Watcher("t$i", $watch)); }
$watch->type(null);
echo "\n";

// References on either side of the write.
class Refs {
    public $slot = 1;
    public int $int = 1;
    public function set($v) { $this->slot = $v; }
    public function setInt($v) { $this->int = $v; }
    public function setRef(&$v) { $this->slot = $v; $v = "changed"; return $this->slot; }
}
for ($i = 0; $i < 3; $i++) {
    $refs = new Refs; $alias = &$refs->slot; $refs->set([$i]); var_dump($alias === [$i]);
    $ints = &$refs->int; $refs->setInt("5"); var_dump($ints);
    try { $refs->setInt("x"); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    $local = "local$i"; var_dump($refs->setRef($local), $local);
    unset($alias, $ints);
}

// Unset, magic, readonly, hooked, private and dynamic properties at one site.
class Magic {
    public $real = 1;
    private $secret = 's';
    public function __set($n, $v) { echo "set $n=", json_encode($v), "\n"; }
    public function __get($n) { echo "get $n\n"; return "magic"; }
    public function write($v) { $this->real = $v; return $this->real; }
}
$m = new Magic;
var_dump($m->write(2)); unset($m->real); var_dump($m->write(3)); $m->secret = 4; var_dump($m->secret);
final class Once {
    public readonly int $x;
    public function set($v) { $this->x = $v; return $this->x; }
}
for ($i = 0; $i < 3; $i++) {
    $once = new Once; var_dump($once->set($i));
    try { $once->set(9); } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
class Hooked {
    public int $h = 1 { get => $this->h * 2; set(int $v) { $this->h = $v + 1; } }
    public function set($v) { return $this->h = $v; }
}
$h = new Hooked; for ($i = 0; $i < 3; $i++) { var_dump($h->set($i), $h->h); }

// One call site, receivers of several classes in every order.
abstract class Shape {
    public $n = 1;
    public function __construct($n) { $this->n = $n; }
    abstract public function size(int|string $by, $more = 10);
    public function name() { return static::class; }
}
class A extends Shape { public function size($by, $more = 10) { return $this->n + $by + $more; } }
class B extends Shape { public function size($by, $more = 20, ...$rest) { return [$this->n, $by, $more, $rest]; } }
class C extends Shape { public function size($by, $more = 30) { $by .= "c"; return func_get_args(); } }
class D extends Shape { public function __call($n, $a) { return [$n, $a]; } public function size(int|string $by, $more = 40): float { return $this->n; } }
class E extends D { public $extra = 1; public function size(int|string $by, $more = 50): float { yield_nothing(); return $by; } }
function yield_nothing() {}
$shapes = [new A(1), new B(2), new C(3), new D(4), new E(5)];
$order = [0, 0, 0, 1, 1, 0, 1, 0, 2, 0, 1, 2, 3, 4, 3, 4, 0, 4, 2, 1, 0];
foreach ($order as $at) {
    $shape = $shapes[$at];
    echo $shape->name(), " ", json_encode($shape->size($at)), " ", json_encode($shape->size($at, "7")), " ", $shape->n, "\n";
}

// Moved, copied and temporary arguments, and what the callee does to them.
class Args {
    public function grow(array $a, string $s) { $a[] = 1; $s .= "!"; return [count($a), $s]; }
    public function many($a, $b, $c, $d, $e, $f) { $x = $f; $f = $a; $a = $x; return [$a, $b, $c, $d, $e, $f, func_get_args()]; }
    public function none() { }
    public function few($a) { return func_num_args(); }
    public function swap($a, $b) { [$a, $b] = [$b, $a]; return $this->pair($a, $b); }
    public function pair($a, $b) { return "$a-$b"; }
    public function trace($a, $b = 2) { $a = "changed"; return str_replace(__FILE__, "FILE", (new Exception)->getTraceAsString()); }
}
$args = new Args; $list = [1, 2]; $text = "t";
for ($i = 0; $i < 3; $i++) {
    echo json_encode([$args->grow($list, $text), $args->grow([...$list, 3], "$text$i"), $list, $text]), "\n";
    echo json_encode($args->many(1, 2.5, "x$i", [$i], null, true)), "\n";
    var_dump($args->none(), $args->few(1, 2, 3));
    echo $args->swap("l$i", "r"), "\n", $args->trace($i), "\n", $args->trace("s", [1], 3), "\n";
    $args->few(new Loud("temp$i")); $kept = new Loud("kept$i"); $args->few($kept); echo "| "; unset($kept); echo "\n";
    try { $args->pair(1); } catch (ArgumentCountError $e) { echo preg_replace('/ in .* on line \d+/', '', $e->getMessage()), "\n"; }
    try { $args->grow(1, 2); } catch (TypeError $e) { echo preg_replace('/, called in .*/', '', $e->getMessage()), "\n"; }
}

// Locals of a frame go in declaration order, after the result is made.
class Leaves {
    public function three() { $a = new Loud("a"); $b = new Loud("b"); $c = new Loud("c"); return $b; }
    public function nested() { $x = new Loud("x"); $r = $this->three(); $y = 1; return $r->name; }
    public function temp() { return (new Loud("gone"))->name; }
}
$leaves = new Leaves;
for ($i = 0; $i < 3; $i++) { echo $leaves->nested(), " ", $leaves->temp(), " "; $k = $leaves->three(); echo "= "; $k = null; echo "\n"; }

// Reads through one site: missing, nullsafe, nested and by reference.
class Node { public $next; public $v = 1; public function __construct($next = null) { $this->next = $next; } public function deep() { return $this->next->next->v; } public function gone() { return $this->nope; } }
$node = new Node(new Node(new Node));
for ($i = 0; $i < 3; $i++) {
    $node->next->next->v = [$i, "v$i", $i / 2][$i];
    var_dump($node->deep(), $node->gone(), $node?->next?->v, $node->next->next->next?->v);
    $r = &$node->next->next->v; $r = "ref$i"; var_dump($node->deep()); unset($r);
    $a = $node->next->next->next; try { var_dump($a->v); $a->go(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
$std = new stdClass; for ($i = 0; $i < 3; $i++) { $std->{"p$i"} = $i; $std->p = $i; var_dump($std->p); }
unset($std->p); var_dump($std->p ?? "none", count((array) $std));
echo "end\n";
--EXPECT--
int(1)
int(1)
int(1)
float(2.5)
float(2.5)
float(2.5)
bool(true)
bool(true)
bool(true)
bool(false)
bool(false)
bool(false)
NULL
NULL
NULL
string(1) "s"
string(1) "s"
string(1) "s"
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
float(0)
float(0)
float(0)
float(-0)
float(-0)
float(-0)
float(NAN)
float(NAN)
float(NAN)
int(-9223372036854775808)
int(-9223372036854775808)
int(-9223372036854775808)
int(0)
float(0)
int(1)
float(1)
float(1.5)
int(0)
string(2) "t0"
int(12)
float(1.25)
int(3)
int(1)
Cannot assign string to property Box::$int of type int 1
Cannot assign array to property Box::$float of type float 1.25
[Undefined variable $missing]
NULL
int(1)
float(1)
int(2)
float(2)
float(1.5)
int(1)
string(2) "t1"
int(12)
float(1.25)
int(3)
int(1)
Cannot assign string to property Box::$int of type int 1
Cannot assign array to property Box::$float of type float 1.25
[Undefined variable $missing]
NULL
int(2)
float(2)
int(3)
float(3)
float(1.5)
int(2)
string(2) "t2"
int(12)
float(1.25)
int(3)
int(1)
Cannot assign string to property Box::$int of type int 1
Cannot assign array to property Box::$float of type float 1.25
[Undefined variable $missing]
NULL
after ~0 sees 1 after ~1 sees 2 after ~2 sees 7 after after ~t0 sees t1 after ~t1 sees t2 after ~t2 sees NULL after 
bool(true)
int(5)
Cannot assign string to property Refs::$int of type int
string(6) "local0"
string(7) "changed"
bool(true)
int(5)
Cannot assign string to property Refs::$int of type int
string(6) "local1"
string(7) "changed"
bool(true)
int(5)
Cannot assign string to property Refs::$int of type int
string(6) "local2"
string(7) "changed"
int(2)
set real=3
get real
string(5) "magic"
set secret=4
get secret
string(5) "magic"
int(0)
Cannot modify readonly property Once::$x
int(1)
Cannot modify readonly property Once::$x
int(2)
Cannot modify readonly property Once::$x
int(0)
int(2)
int(1)
int(4)
int(2)
int(6)
A 11 8 1
A 11 8 1
A 11 8 1
B [2,1,20,[]] [2,1,"7",[]] 2
B [2,1,20,[]] [2,1,"7",[]] 2
A 11 8 1
B [2,1,20,[]] [2,1,"7",[]] 2
A 11 8 1
C ["2c"] ["2c","7"] 3
A 11 8 1
B [2,1,20,[]] [2,1,"7",[]] 2
C ["2c"] ["2c","7"] 3
D 4 4 4
E 4 4 5
D 4 4 4
E 4 4 5
A 11 8 1
E 4 4 5
C ["2c"] ["2c","7"] 3
B [2,1,20,[]] [2,1,"7",[]] 2
A 11 8 1
[[3,"t!"],[4,"t0!"],[1,2],"t"]
[true,2.5,"x0",[0],null,1,[true,2.5,"x0",[0],null,1]]
NULL
int(3)
r-l0
#0 FILE(139): Args->trace('changed')
#1 {main}
#0 FILE(139): Args->trace('changed', Array, 3)
#1 {main}
~temp0 | ~kept0 
Too few arguments to function Args::pair(), 1 passed and exactly 2 expected
Args::grow(): Argument #1 ($a) must be of type array, int given
[[3,"t!"],[4,"t1!"],[1,2],"t"]
[true,2.5,"x1",[1],null,1,[true,2.5,"x1",[1],null,1]]
NULL
int(3)
r-l1
#0 FILE(139): Args->trace('changed')
#1 {main}
#0 FILE(139): Args->trace('changed', Array, 3)
#1 {main}
~temp1 | ~kept1 
Too few arguments to function Args::pair(), 1 passed and exactly 2 expected
Args::grow(): Argument #1 ($a) must be of type array, int given
[[3,"t!"],[4,"t2!"],[1,2],"t"]
[true,2.5,"x2",[2],null,1,[true,2.5,"x2",[2],null,1]]
NULL
int(3)
r-l2
#0 FILE(139): Args->trace('changed')
#1 {main}
#0 FILE(139): Args->trace('changed', Array, 3)
#1 {main}
~temp2 | ~kept2 
Too few arguments to function Args::pair(), 1 passed and exactly 2 expected
Args::grow(): Argument #1 ($a) must be of type array, int given
~a ~c ~x ~b b ~gone gone ~a ~c = ~b 
~a ~c ~x ~b b ~gone gone ~a ~c = ~b 
~a ~c ~x ~b b ~gone gone ~a ~c = ~b 
[Undefined property: Node::$nope]
int(0)
NULL
int(1)
NULL
string(4) "ref0"
[Attempt to read property "v" on null]
NULL
Call to a member function go() on null
[Undefined property: Node::$nope]
string(2) "v1"
NULL
int(1)
NULL
string(4) "ref1"
[Attempt to read property "v" on null]
NULL
Call to a member function go() on null
[Undefined property: Node::$nope]
int(1)
NULL
int(1)
NULL
string(4) "ref2"
[Attempt to read property "v" on null]
NULL
Call to a member function go() on null
int(0)
int(1)
int(2)
string(4) "none"
int(3)
end
