--TEST--
Lists, texts, count() and method calls with computed arguments in running loops
--FILE--
<?php
// Lists, texts, count() and calls of `$this` in loops that Tier 2 runs.
final class Circle
{
    private const PI = 3.0;
    public int $calls = 0;
    public array $list = [4, 5, 6];
    public function __construct(private float $r, protected string $label = 'circle') {}
    public function area(): float { return self::PI * $this->square($this->r); }
    private function square(float $v): float { return $v * $v; }
    public function add(int $a, int $b): int { $this->calls++; return $a + $b; }
    public function sum(int $n): int { $s = 0; for ($i = 0; $i < $n; $i++) { $s += $this->add($this->list[$i % 3], $i * 2); } return $s; }
    public function name(): string { return $this->label; }
    public function describe(string $prefix = 'shape'): string { return $prefix . ':' . $this->name(); }
    public function tags(): array { return [$this->label, 'round']; }
    public function change(array $a, int $x): array { $a[] = $x; return $a; }
    public function reference(int &$x, int $by): void { $x += $by; }
    public function rest(...$all): int { return count($all); }
    public function me(): static { return $this; }
    public function __call($name, $arguments) { return $name . count($arguments); }
    public static function twice(int $x): int { return $x * 2; }
}

class Loud
{
    public static array $log = [];
    public function __construct(public string $n) {}
    public function __destruct() { self::$log[] = 'gone ' . $this->n; }
    public function __toString(): string { self::$log[] = 'text ' . $this->n; return $this->n; }
    public function get(int $x): int { return $x + 1; }
}

function lists(int $n): array {
    $all = []; $size = 0;
    for ($i = 0; $i < $n; $i++) {
        $pair = [$i, $i * 2];
        $deep = [$pair, 'x', null, true, 1.5];
        $size += count($pair) + sizeof($deep);
        $deep[0][0] = 9;
        if ($i % 40 === 0) { $all[] = $deep; $all[] = $pair; }
    }
    return [$size, $all];
}

function texts(int $n, $null, bool $yes, bool $no, float $f): array {
    $size = 0; $kept = [];
    for ($i = 0; $i < $n; $i++) {
        $a = $i . ':' . -$i;
        $b = $a . $null . $yes . $no . '|';
        $c = $a . $a;
        $a = $a . $b;
        $size += strlen($a) + strlen($c);
        if ($i % 30 === 0) { $kept[] = $a; $kept[] = $b; $kept[] = $c; $kept[] = $null . $yes; $kept[] = PHP_INT_MIN . $i; }
    }
    for ($i = 0; $i < $n; $i++) { $d = $i . $f; $d = $f . $d; }
    $kept[] = $d;
    return [$size, $kept];
}

function objects(int $n, Loud $loud): int {
    $size = 0;
    for ($i = 0; $i < $n; $i++) {
        $s = 'a' . $loud . $i;
        $size += strlen($s);
    }
    return $size;
}

function kept(int $n): int {
    $size = 0;
    for ($i = 0; $i < $n; $i++) {
        $one = new Loud('n' . $i);
        $list = [$one, $i];
        $one = null;
        $size += count($list);
        $list = [$i];
    }
    return $size;
}

function references(int $n): array {
    $x = 1; $r = &$x; $l = [];
    for ($i = 0; $i < $n; $i++) {
        $x = $i;
        $l = [$x, $r . '!', $i];
        $r = $r . 'z';
    }
    return $l;
}

function methods(Circle $c, int $n, array $q): array {
    $area = 0.0; $size = 0; $sum = 0; $by = 0;
    for ($i = 0; $i < $n; $i++) {
        $area += $c->area();
        $size += strlen($c->describe()) + count($c->tags());
        $sum += $c->add($q[$i % 3], $i + 1);
        $q = $c->change($q, $i * 3);
    }
    for ($i = 0; $i < $n; $i++) { $c->reference($by, $q[1]); }
    for ($i = 0; $i < $n; $i++) { $sum += $c->rest($q[1], $i * 2); }
    for ($i = 0; $i < $n; $i++) { $m = $c->missing($q[1], $i * 2); }
    for ($i = 0; $i < $n; $i++) { $sum += $c->twice($q[1]); }
    return [$area, $size, $sum, count($q), $by, $m];
}

class A { private function f(int $x): string { return "A$x"; } public function go(int $n): string { $s = ''; for ($i = 0; $i < $n; $i++) { $s = $this->f($i + 1); } return $s; } }
class B extends A { public function f(int $x): string { return "B$x"; } }
class P { protected function f(int $x): string { return "P$x"; } public function go(int $n): string { $s = ''; for ($i = 0; $i < $n; $i++) { $s = $this->f($i + 1); } return $s; } }
class Q extends P { protected function f(int $x): string { return "Q$x"; } }

function many(array $all, int $n): string {
    $s = ''; $k = count($all);
    for ($i = 0; $i < $n; $i++) { $o = $all[$i % $k]; $s = $s . $o->go($i % 5) . ','; }
    return md5($s);
}

function undefined(int $n): int {
    $size = 0;
    for ($i = 0; $i < $n; $i++) {
        if ($i === $n - 1) { $t = $nothing . 'x'; $l = [$nothing, 'y' . $nothing]; $size += strlen($t) + count($l); }
        $size++;
    }
    return $size;
}

function attempt(callable $f): void {
    try { var_dump($f()); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), ' #', count($e->getTrace()), "\n"; }
}

function counted($values, int $n): int { $s = 0; for ($i = 0; $i < $n; $i++) { $s += count($values[$i === $n - 1 ? 1 : 0]); } return $s; }
function throwing(Circle $c, $q, int $n): int { $s = 0; for ($i = 0; $i < $n; $i++) { $s += $c->add($q[$i === $n - 1 ? 1 : 0], $i * 2); } return $s; }
function hidden(Circle $c, int $n) { for ($i = 0; $i < $n; $i++) { $x = $c->square($i * 1.0); } return $x; }
function temporary(int $n): int { $s = 0; for ($i = 0; $i < $n; $i++) { $s += (new Loud("t$i"))->get($i * 2); } return $s; }
function arrays(int $n) { $l = [1]; for ($i = 0; $i < $n; $i++) { $s = ($i === $n - 1 ? $l : 'a') . $i; } return $s; }

// The third argument is not an int: the call stops in Tier 2 when the temporary
// object has already been taken from its register.
function given_back(Circle $c, array $q, int $n): array {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += (new Loud("g$i"))->get($q[$i % 3]); }
    for ($i = 0; $i < $n; $i++) { $s += $c->me()->add($q[$i % 3], $i * 2); }
    return [$s, $c->calls];
}

abstract class Shape { public function __construct(protected string $label) {} abstract public function area(); public function twice() { return $this->area() . '/' . $this->area(); } }
final class Disc extends Shape {
    private const PI = 3.0;
    public array $items = ['a' => 1, 'b' => null];
    public function __construct(private int|float|string $r) { parent::__construct('disc'); }
    public function area(): float { return self::PI * $this->square($this->r); }
    private function square(float $v): float { return $v * $v; }
    public function has(string $key): bool { return isset($this->items[$key]); }
    public function grow($r) { $this->r = $r; }
}
final class Box extends Shape { public function area() { return 'box'; } }
function shapes(array $all, int $n): array {
    $sum = 0.0; $found = 0; $text = '';
    for ($i = 0; $i < $n; $i++) {
        $one = $all[$i % 2];
        $sum += $one->area();
        $key = $i % 3 === 0 ? 'a' : ($i % 3 === 1 ? 'b' : 'c');
        if ($one->has($key)) { $found++; }
        $text = $i . $text;
        $text = 'z' . $one->twice();
        if ($i === $n - 10) { $one->grow(5); }
    }
    return [$sum, $found, $text];
}
function mixed_shapes(array $all, int $n): string { $s = ''; for ($i = 0; $i < $n; $i++) { $one = $all[$i % 2]; $s = $one->twice() . $one->area(); } return $s; }

for ($round = 0; $round < 2; $round++) {
    $c = new Circle(2.0);
    echo json_encode(lists(200)), "\n", json_encode(texts(200, null, true, false, 0.1)), "\n";
    $loud = new Loud('v');
    var_dump(objects(100, $loud), count(Loud::$log)); Loud::$log = [];
    var_dump(kept(100), implode(',', Loud::$log)); Loud::$log = [];
    unset($loud); var_dump(Loud::$log); Loud::$log = [];
    echo json_encode(references(100)), "\n", json_encode(methods($c, 200, [1, 2, 3])), "\n";
    var_dump($c->sum(500), $c->calls);
    var_dump((new B)->go(300), (new A)->go(300), (new Q)->go(300), (new P)->go(300), many([new A, new B, new P, new Q], 300));
    var_dump(undefined(200));
    attempt(fn() => counted([[1, 2], 5], 200));
    attempt(fn() => throwing($c, [1, 'no'], 200));
    attempt(fn() => throwing($c, [1, null], 200));
    attempt(fn() => hidden($c, 200));
    attempt(fn() => temporary(100)); echo md5(implode(',', Loud::$log)), "\n"; Loud::$log = [];
    foreach ([[1, 2, '7'], [1, 2, 3.0], [1, 2, true], [1, 2, 'no']] as $q) {
        attempt(fn() => given_back($c, $q, 100));
        echo md5(implode(',', Loud::$log)), ' ', count(Loud::$log), "\n"; Loud::$log = [];
    }
    attempt(fn() => arrays(200));
    echo json_encode(shapes([new Disc(2), new Disc(1.5)], 300)), mixed_shapes([new Disc(2), new Box('b')], 300), "\n";
    attempt(function () { $bad = new Disc(2); $bad->grow('no'); return shapes([new Disc(1), $bad], 300); });
}
--EXPECTF--
[1400,[[[9,0],"x",null,true,1.5],[0,0],[[9,80],"x",null,true,1.5],[40,80],[[9,160],"x",null,true,1.5],[80,160],[[9,240],"x",null,true,1.5],[120,240],[[9,320],"x",null,true,1.5],[160,320]]]
[5916,["0:00:01|","0:01|","0:00:0","1","-92233720368547758080","30:-3030:-301|","30:-301|","30:-3030:-30","1","-922337203685477580830","60:-6060:-601|","60:-601|","60:-6060:-60","1","-922337203685477580860","90:-9090:-901|","90:-901|","90:-9090:-90","1","-922337203685477580890","120:-120120:-1201|","120:-1201|","120:-120120:-120","1","-9223372036854775808120","150:-150150:-1501|","150:-1501|","150:-150150:-150","1","-9223372036854775808150","180:-180180:-1801|","180:-1801|","180:-180180:-180","1","-9223372036854775808180","0.11990.1"]]
int(390)
int(100)
int(200)
string(889) "gone n0,gone n1,gone n2,gone n3,gone n4,gone n5,gone n6,gone n7,gone n8,gone n9,gone n10,gone n11,gone n12,gone n13,gone n14,gone n15,gone n16,gone n17,gone n18,gone n19,gone n20,gone n21,gone n22,gone n23,gone n24,gone n25,gone n26,gone n27,gone n28,gone n29,gone n30,gone n31,gone n32,gone n33,gone n34,gone n35,gone n36,gone n37,gone n38,gone n39,gone n40,gone n41,gone n42,gone n43,gone n44,gone n45,gone n46,gone n47,gone n48,gone n49,gone n50,gone n51,gone n52,gone n53,gone n54,gone n55,gone n56,gone n57,gone n58,gone n59,gone n60,gone n61,gone n62,gone n63,gone n64,gone n65,gone n66,gone n67,gone n68,gone n69,gone n70,gone n71,gone n72,gone n73,gone n74,gone n75,gone n76,gone n77,gone n78,gone n79,gone n80,gone n81,gone n82,gone n83,gone n84,gone n85,gone n86,gone n87,gone n88,gone n89,gone n90,gone n91,gone n92,gone n93,gone n94,gone n95,gone n96,gone n97,gone n98,gone n99"
array(1) {
  [0]=>
  string(6) "gone v"
}
[99,"99!",99]
[2400,2800,21699,203,400,"missing2"]
int(251999)
int(700)
string(4) "A300"
string(4) "A300"
string(4) "Q300"
string(4) "P300"
string(32) "61c93754a40743412166f7ae5b018dfb"

Warning: Undefined variable $nothing in %s on line 120

Warning: Undefined variable $nothing in %s on line 120

Warning: Undefined variable $nothing in %s on line 120
int(203)
TypeError: count(): Argument #1 ($value) must be of type Countable|array, int given @130 #3
TypeError: Circle::add(): Argument #1 ($a) must be of type int, string given, called in %s on line 131 @11 #4
TypeError: Circle::add(): Argument #1 ($a) must be of type int, null given, called in %s on line 131 @11 #4
string(7) "square1"
int(10000)
f0e96310050502dedec0fafc8ff19c6f
array(2) {
  [0]=>
  int(10662)
  [1]=>
  int(1198)
}
a1567842f7ad8e7da1611b64263d484f 100
array(2) {
  [0]=>
  int(10398)
  [1]=>
  int(1298)
}
a1567842f7ad8e7da1611b64263d484f 100
array(2) {
  [0]=>
  int(10266)
  [1]=>
  int(1398)
}
a1567842f7ad8e7da1611b64263d484f 100
TypeError: Loud::get(): Argument #1 ($x) must be of type int, string given, called in %s on line 140 @30 #4
34e3b7eca0ce903866c417428853d4a5 3

Warning: Array to string conversion in %s on line 134
string(8) "Array199"
[3064.5,100,"z6.75\/6.75"]box/boxbox
TypeError: Disc::square(): Argument #1 ($v) must be of type float, string given, called in %s on line 150 @151 #5
[1400,[[[9,0],"x",null,true,1.5],[0,0],[[9,80],"x",null,true,1.5],[40,80],[[9,160],"x",null,true,1.5],[80,160],[[9,240],"x",null,true,1.5],[120,240],[[9,320],"x",null,true,1.5],[160,320]]]
[5916,["0:00:01|","0:01|","0:00:0","1","-92233720368547758080","30:-3030:-301|","30:-301|","30:-3030:-30","1","-922337203685477580830","60:-6060:-601|","60:-601|","60:-6060:-60","1","-922337203685477580860","90:-9090:-901|","90:-901|","90:-9090:-90","1","-922337203685477580890","120:-120120:-1201|","120:-1201|","120:-120120:-120","1","-9223372036854775808120","150:-150150:-1501|","150:-1501|","150:-150150:-150","1","-9223372036854775808150","180:-180180:-1801|","180:-1801|","180:-180180:-180","1","-9223372036854775808180","0.11990.1"]]
int(390)
int(100)
int(200)
string(889) "gone n0,gone n1,gone n2,gone n3,gone n4,gone n5,gone n6,gone n7,gone n8,gone n9,gone n10,gone n11,gone n12,gone n13,gone n14,gone n15,gone n16,gone n17,gone n18,gone n19,gone n20,gone n21,gone n22,gone n23,gone n24,gone n25,gone n26,gone n27,gone n28,gone n29,gone n30,gone n31,gone n32,gone n33,gone n34,gone n35,gone n36,gone n37,gone n38,gone n39,gone n40,gone n41,gone n42,gone n43,gone n44,gone n45,gone n46,gone n47,gone n48,gone n49,gone n50,gone n51,gone n52,gone n53,gone n54,gone n55,gone n56,gone n57,gone n58,gone n59,gone n60,gone n61,gone n62,gone n63,gone n64,gone n65,gone n66,gone n67,gone n68,gone n69,gone n70,gone n71,gone n72,gone n73,gone n74,gone n75,gone n76,gone n77,gone n78,gone n79,gone n80,gone n81,gone n82,gone n83,gone n84,gone n85,gone n86,gone n87,gone n88,gone n89,gone n90,gone n91,gone n92,gone n93,gone n94,gone n95,gone n96,gone n97,gone n98,gone n99"
array(1) {
  [0]=>
  string(6) "gone v"
}
[99,"99!",99]
[2400,2800,21699,203,400,"missing2"]
int(251999)
int(700)
string(4) "A300"
string(4) "A300"
string(4) "Q300"
string(4) "P300"
string(32) "61c93754a40743412166f7ae5b018dfb"

Warning: Undefined variable $nothing in %s on line 120

Warning: Undefined variable $nothing in %s on line 120

Warning: Undefined variable $nothing in %s on line 120
int(203)
TypeError: count(): Argument #1 ($value) must be of type Countable|array, int given @130 #3
TypeError: Circle::add(): Argument #1 ($a) must be of type int, string given, called in %s on line 131 @11 #4
TypeError: Circle::add(): Argument #1 ($a) must be of type int, null given, called in %s on line 131 @11 #4
string(7) "square1"
int(10000)
f0e96310050502dedec0fafc8ff19c6f
array(2) {
  [0]=>
  int(10662)
  [1]=>
  int(1198)
}
a1567842f7ad8e7da1611b64263d484f 100
array(2) {
  [0]=>
  int(10398)
  [1]=>
  int(1298)
}
a1567842f7ad8e7da1611b64263d484f 100
array(2) {
  [0]=>
  int(10266)
  [1]=>
  int(1398)
}
a1567842f7ad8e7da1611b64263d484f 100
TypeError: Loud::get(): Argument #1 ($x) must be of type int, string given, called in %s on line 140 @30 #4
34e3b7eca0ce903866c417428853d4a5 3

Warning: Array to string conversion in %s on line 134
string(8) "Array199"
[3064.5,100,"z6.75\/6.75"]box/boxbox
TypeError: Disc::square(): Argument #1 ($v) must be of type float, string given, called in %s on line 150 @151 #5
