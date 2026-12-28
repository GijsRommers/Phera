--TEST--
A converted assignment is reported once and before it is made, and a handler that throws leaves the old value
--FILE--
<?php
// Results of increments, hooks, conversions reported once, and handlers that throw during a conversion.
class C { public int $p = 1; public ?string $s = "1"; public static int $q = 1; public float $f = 1.0; public int|string $u = 1; public ?C $o = null; public array $a = []; }
class T { public int|string $a = 1; public int $b = 1; public ?float $g = 1.0; public int|float $h = 1; }
class H { public string $w = "1" { get => $this->w . "0"; } public int $z = 1 { set => $value * 2; } public int $r { get => 7; set { echo "<set ", json_encode($value), ">"; } } }
class M { public int $x = 1; public string $t = "a"; function __get($n) { echo "<get $n>"; return 5; } function __set($n, $v) { echo "<set $n ", json_encode($v), ">"; } }
function say($n, $m) { echo "[$m]"; return true; }
set_error_handler('say');
function locals(C $c) {
    $s = &$c->s; $s = "5";
    var_dump(++$s, $s, $s++, $s, --$s, $s--, $s);
    $f = &$c->f; $f = 2; var_dump(++$f, $f++, $f);
    $p = &$c->p; $p = 3; var_dump(++$p, $p--, --$p);
    $n = &$c->s; $n = null; var_dump(++$n, $n);
    $n = "ab"; var_dump(++$n, $n);
}
locals(new C);
function hooks() {
    $h = new H;
    var_dump($h->w .= 1, $h->w += 1, ++$h->w, $h->w++, $h->w = 5, $h->z += 1.5, $h->z = 3, ++$h->z, $h->r += 1, $h->r = 2, ++$h->r, $h->r--);
    var_dump($h);
}
hooks();
function magic() {
    $m = new M; unset($m->x, $m->t);
    var_dump($m->x += 1, $m->t .= 1, ++$m->t, $m->x = 4, $m->y += 2, $m);
}
magic();
function once(C $c) {
    $r = &$c->p;
    $c->p = 1.5; var_dump($c->p);
    foreach ([2.5, "3"] as $c->p) { var_dump($c->p); }
    [$c->p] = [4.5]; var_dump($c->p);
    ['x' => $c->p, 'y' => $c->f] = ['x' => 5.5, 'y' => 2]; var_dump($c->p, $c->f);
    $c->p += 1.25; var_dump($c->p); $c->p++; $c->p -= 0.5; var_dump($c->p);
    $r = 9.5; $r += 0.75; var_dump($r, $r = 1.25);
}
once(new C);
function two() {
    $t = new T; $t->a = &$t->b;
    var_dump($t->a += 1.5, $t->b += 1.5, $t->a = 2.5);
    try { var_dump($t->a .= "1"); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    var_dump($t);
    $u = new T; $u->g = 2.0; $u->h = &$u->g;
    try { var_dump($u->h += 1, ++$u->h, $u->h = 5); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
    var_dump($u);
}
two();
set_error_handler(function ($n, $m) { throw new Exception($m); });
function show(Throwable $e) { do { echo get_class($e), ": ", $e->getMessage(), "\n"; } while ($e = $e->getPrevious()); }
function throws(C $c) {
    $k = "unset"; $x = 2.5; $y = "3.5";
    foreach ([
        'prop' => function () use ($c, &$k) { $k = $c->p = 2.5; },
        'prop var' => function () use ($c, &$k, $x) { $c->p = $x; $k = 1; },
        'prop string' => function () use ($c, &$k, $y) { $k = $c->p = $y; },
        'prop op' => function () use ($c, &$k) { $k = $c->p += 1.5; },
        'path' => function () use ($c, &$k) { $c->o ??= new C; $k = $c->o->p = 2.5; },
        'path op' => function () use ($c, &$k) { $k = $c->o->p += 1.5; },
        'static' => function () use (&$k) { $k = C::$q = 2.5; },
        'static op' => function () use (&$k) { $k = C::$q += 1.5; },
        'list' => function () use ($c, &$k) { [$c->p] = [6.5]; $k = 1; },
        'each' => function () use ($c, &$k) { foreach ([6.5] as $c->p) { echo "body"; } $k = 1; },
        'dynamic' => function () use ($c, &$k) { $n = 'p'; $k = $c->$n = 2.5; },
        'static dynamic' => function () use (&$k) { $n = 'q'; $k = C::$$n = 2.5; },
        'union' => function () use ($c, &$k) { $k = $c->u = 2.5; },
    ] as $name => $f) {
        try { $f(); echo "$name: no throw\n"; } catch (Throwable $e) { echo "$name: "; show($e); }
        var_dump($k, $c->p, C::$q, $c->o?->p, $c->u);
    }
}
throws(new C);
function refs(C $c) {
    $k = "unset"; $r = &$c->p; $q = &C::$q; $list = [&$c->p];
    foreach ([
        'ref' => function () use (&$r, &$k) { $k = $r = 2.5; },
        'ref op' => function () use (&$r, &$k) { $k = $r += 1.5; },
        'ref string' => function () use (&$r, &$k) { $k = $r = "2.5"; },
        'ref prop' => function () use ($c, &$k) { $k = $c->p = 2.5; },
        'ref prop op' => function () use ($c, &$k) { $k = $c->p += 1.5; },
        'ref static' => function () use (&$k) { $k = C::$q = 2.5; },
        'ref static op' => function () use (&$k) { $k = C::$q += 1.5; },
        'element' => function () use (&$list, &$k) { $k = $list[0] = 2.5; },
        'element op' => function () use (&$list, &$k) { $k = $list[0] += 1.5; },
        'each' => function () use (&$r, &$k) { foreach ([2.5] as $r) { echo "body"; } $k = 1; },
        'list' => function () use (&$r, &$k) { [$r] = [2.5]; $k = 1; },
        'by argument' => function () use (&$r, &$k) { (function (&$z) { $z = 2.5; })($r); $k = 1; },
    ] as $name => $f) {
        try { $f(); echo "$name: no throw\n"; } catch (Throwable $e) { echo "$name: "; show($e); }
        var_dump($k, $c->p, C::$q, $list);
    }
}
refs(new C);
--EXPECT--
string(1) "6"
string(1) "6"
string(1) "6"
string(1) "7"
string(1) "6"
string(1) "6"
string(1) "5"
float(3)
float(3)
float(4)
int(4)
int(4)
int(2)
string(1) "1"
string(1) "1"
[Increment on non-numeric string is deprecated, use str_increment() instead]string(2) "ac"
string(2) "ac"
[Implicit conversion from float 2.5 to int loses precision]<set 8><set 2><set 8><set 6>string(3) "101"
int(1011)
int(10111)
string(6) "101110"
string(1) "5"
float(2.5)
int(3)
int(7)
int(8)
int(2)
int(8)
int(7)
object(H)#1 (2) {
  ["w"]=>
  string(1) "5"
  ["z"]=>
  int(14)
}
<get x><set x 6><get t><set t "51"><get t><set t 6><set x 4><get y><set y 7>int(6)
string(2) "51"
int(6)
int(4)
int(7)
object(M)#1 (0) {
  ["x"]=>
  uninitialized(int)
  ["t"]=>
  uninitialized(string)
}
[Implicit conversion from float 1.5 to int loses precision]int(1)
[Implicit conversion from float 2.5 to int loses precision]int(2)
int(3)
[Implicit conversion from float 4.5 to int loses precision]int(4)
[Implicit conversion from float 5.5 to int loses precision]int(5)
float(2)
[Implicit conversion from float 6.25 to int loses precision]int(6)
[Implicit conversion from float 6.5 to int loses precision]int(6)
[Implicit conversion from float 9.5 to int loses precision][Implicit conversion from float 9.75 to int loses precision][Implicit conversion from float 1.25 to int loses precision]int(9)
int(1)
[Implicit conversion from float 2.5 to int loses precision][Implicit conversion from float 2.5 to int loses precision][Implicit conversion from float 3.5 to int loses precision][Implicit conversion from float 3.5 to int loses precision][Implicit conversion from float 2.5 to int loses precision]int(2)
int(3)
int(2)
Cannot assign string to reference held by property T::$b of type int and property T::$a of type string|int, as this would result in an inconsistent type conversion
object(T)#1 (4) {
  ["a"]=>
  &int(2)
  ["b"]=>
  &int(2)
  ["g"]=>
  float(1)
  ["h"]=>
  int(1)
}
Cannot assign int to reference held by property T::$g of type ?float and property T::$h of type int|float, as this would result in an inconsistent type conversion
object(T)#3 (4) {
  ["a"]=>
  int(1)
  ["b"]=>
  int(1)
  ["g"]=>
  &float(4)
  ["h"]=>
  &float(4)
}
prop: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
NULL
int(1)
prop var: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
NULL
int(1)
prop string: Exception: Implicit conversion from float-string "3.5" to int loses precision
string(5) "unset"
int(1)
int(1)
NULL
int(1)
prop op: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
NULL
int(1)
path: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
path op: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
static: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
static op: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
list: Exception: Implicit conversion from float 6.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
each: Exception: Implicit conversion from float 6.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
dynamic: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
static dynamic: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
union: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
int(1)
int(1)
ref: TypeError: Cannot assign float to reference held by property C::$p of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
ref op: TypeError: Cannot assign float to reference held by property C::$p of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
ref string: TypeError: Cannot assign string to reference held by property C::$p of type int
Exception: Implicit conversion from float-string "2.5" to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
ref prop: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
ref prop op: TypeError: Cannot assign float to reference held by property C::$p of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
ref static: Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
ref static op: TypeError: Cannot assign float to reference held by property C::$q of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
element: TypeError: Cannot assign float to reference held by property C::$p of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
element op: TypeError: Cannot assign float to reference held by property C::$p of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
each: TypeError: Cannot assign float to reference held by property C::$p of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
list: TypeError: Cannot assign float to reference held by property C::$p of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
by argument: TypeError: Cannot assign float to reference held by property C::$p of type int
Exception: Implicit conversion from float 2.5 to int loses precision
string(5) "unset"
int(1)
int(1)
array(1) {
  [0]=>
  &int(1)
}
