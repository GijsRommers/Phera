--TEST--
ArrayAccess in PHP code, undeclared properties and destructuring
--FILE--
<?php
ob_start(fn($out) => str_replace(__FILE__, 'test.php', preg_replace('/#\d+ /', '', $out)));
// ArrayAccess in PHP, undeclared properties, destructuring
class AA implements ArrayAccess, Countable {
    public $d = ['k' => 1, 'n' => null, 'z' => 0, 'arr' => ['x' => 1]];
    public $log = [];
    function offsetGet($o): mixed { $this->log[] = ['get', $o]; return $this->d[$o] ?? "none"; }
    function offsetSet($o, $v): void { $this->log[] = ['set', $o]; if ($o === null) $this->d[] = $v; else $this->d[$o] = $v; }
    function offsetExists($o): bool { $this->log[] = ['exists', $o]; return isset($this->d[$o]); }
    function offsetUnset($o): void { $this->log[] = ['unset', $o]; unset($this->d[$o]); }
    function count(): int { return count($this->d); }
}
function show($l, $v) { echo $l, ': '; var_dump($v); }
$o = new AA;
for ($i = 0; $i < 3; $i++) {
    show('get', $o['k']); show('get missing', $o['nope']); show('int', $o[$i]); show('float', $o[1.5]); show('null', $o[null]); show('bool', $o[true]);
    show('isset', isset($o['k'])); show('isset n', isset($o['n'])); show('isset missing', isset($o['q']));
    show('coalesce', $o['k'] ?? 'd'); show('coalesce missing', $o['q'] ?? 'd'); show('empty', empty($o['z'])); show('empty k', empty($o['k']));
    $o['w'] = $i; $o[] = "app$i"; $r = $o['v'] = $i * 2; show('r', $r);
    unset($o['w']); unset($o['never']);
    show('nested', $o['arr']['x']); show('nested isset', isset($o['arr']['y']));
    $o['k'] .= 'x'; $o['cnt'] = ($o['cnt'] ?? 0) + 1;
}
var_dump($o->log, $o->d);
class Typed implements ArrayAccess {
    function offsetGet(mixed $o): mixed { return gettype($o); }
    function offsetSet(mixed $o, mixed $v): void { echo "set ", var_export($o, true), "\n"; }
    function offsetExists(mixed $o): bool { return $o === 'yes'; }
    function offsetUnset(mixed $o): void { echo "unset ", var_export($o, true), "\n"; }
}
$t = new Typed; $u = 'yes'; $ru = &$u;
foreach ([1, 'a', 1.5, null, true, [1], $t] as $k) { echo $t[$k], "\n"; if (!is_object($k)) { $t[$k] = 1; unset($t[$k]); } }
var_dump(isset($t[$u]), isset($t['no']), $t[$ru]);
class StrKey implements ArrayAccess {
    function offsetGet($o): string { return strtoupper($o); }
    function offsetSet($o, $v): void {}
    function offsetExists($o): bool { return true; }
    function offsetUnset($o): void {}
}
$s = new StrKey; echo $s['abc'], "\n";
class Thrower implements ArrayAccess {
    function offsetGet($o): mixed { throw new RuntimeException("get $o"); }
    function offsetSet($o, $v): void { throw new RuntimeException("set $o"); }
    function offsetExists($o): bool { throw new RuntimeException("exists $o"); }
    function offsetUnset($o): void { throw new RuntimeException("unset $o"); }
}
function f1($t) { return $t['a']; } function f2($t) { $t['b'] = [1, 2]; } function f3($t) { return isset($t['c']); } function f4($t) { unset($t['d']); }
foreach (['f1', 'f2', 'f3', 'f4'] as $f) for ($i = 0; $i < 2; $i++) try { $f(new Thrower); } catch (RuntimeException $e) { echo $e->getMessage(), ' line ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
class BadRet implements ArrayAccess {
    #[ReturnTypeWillChange] function offsetGet($o) { return $this->x[$o]; }
    public $x = ['a' => 5];
    #[ReturnTypeWillChange] function offsetSet($o, $v) { $this->x[$o] = $v; return 99; }
    #[ReturnTypeWillChange] function offsetExists($o) { return $this->x[$o] ?? 0; }
    #[ReturnTypeWillChange] function offsetUnset($o) { return new class { function __destruct() { echo "gone\n"; } }; }
}
$b = new BadRet; var_dump($b['a'], isset($b['a']), isset($b['b'])); $x = $b['c'] = 3; var_dump($x, $b['c']); unset($b['a']); echo "after\n"; var_dump($b['missing']);
class Holder { public $app; protected ?AA $p; function __construct($a) { $this->app = $a; $this->p = $a; } function g($k) { return [$this->app[$k], isset($this->app[$k]), $this->p[$k], isset($this->p['q']), $this->p['arr']['x']]; } }
$h = new Holder(new AA); for ($i = 0; $i < 3; $i++) var_dump($h->g('k'));
class Ref implements ArrayAccess { private $a = ['l' => [1]]; function &offsetGet($o): mixed { return $this->a[$o]; } function offsetSet($o, $v): void { $this->a[$o] = $v; } function offsetExists($o): bool { return isset($this->a[$o]); } function offsetUnset($o): void { unset($this->a[$o]); } }
$r = new Ref; $r['l'][] = 2; var_dump($r['l'], isset($r['l']));
class Rec implements ArrayAccess { public $depth = 0; function offsetGet($o): mixed { return $o > 0 ? $this[$o - 1] + 1 : 0; } function offsetSet($o, $v): void {} function offsetExists($o): bool { return $o == 0 || isset($this[$o - 1]); } function offsetUnset($o): void { if ($o) unset($this[$o - 1]); else echo "bottom\n"; } }
$q = new Rec; var_dump($q[200], isset($q[200])); unset($q[200]);
class Gen implements ArrayAccess { function offsetGet($o): Generator { yield $o; } function offsetSet($o, $v): void {} function offsetExists($o): bool { return true; } function offsetUnset($o): void {} }
foreach ((new Gen)['z'] as $v) var_dump($v);
class Sub extends ArrayObject { function offsetGet(mixed $k): mixed { return 'sub ' . (parent::offsetExists($k) ? parent::offsetGet($k) : '-'); } }
$sub = new Sub(['a' => 1]); $sub['b'] = 2; var_dump($sub['a'], $sub['b'], $sub['c'], isset($sub['a']), isset($sub['c'])); unset($sub['a']); var_dump(count($sub));
class Args implements ArrayAccess { function offsetGet($o): mixed { return func_get_args(); } function offsetSet($o, $v): void { var_dump(func_num_args()); } function offsetExists($o): bool { return true; } function offsetUnset($o): void {} }
$a = new Args; var_dump($a['x']); $a['y'] = 1;
class Def implements ArrayAccess { function offsetGet($o, $extra = 5): mixed { return $extra; } function offsetSet($o, $v): void {} function offsetExists($o): bool { return true; } function offsetUnset($o): void {} }
var_dump((new Def)['x']);
// destructors around
class D { function __construct(public $n) {} function __destruct() { echo "D{$this->n}\n"; } }
function guarded() { $keep = new D('keep'); $o = new AA; $o['obj'] = new D('in'); $o['obj'] = 5; echo "replaced\n"; $x = $o['k']; isset($o['k']); unset($o['k']); $z = (new AA)['k']; return $x; }
var_dump(guarded());
// undeclared properties
function wr($o, $v) { $o->foo = $v; $o->bar = $v; return $o->foo; }
function rd($o) { return [$o->foo ?? 'null', isset($o->bar), $o->bar ?? 'q', empty($o->foo)]; }
for ($i = 0; $i < 3; $i++) { $s = new stdClass; var_dump(wr($s, $i), rd($s)); $c = clone $s; $c->foo = 'c'; var_dump($s->foo, $c->foo); unset($s->foo); var_dump(rd($s)); }
#[AllowDynamicProperties] class Dyn { private $foo = 'priv'; function in($v) { $this->foo = $v; return $this->foo; } }
class DynChild extends Dyn { function own($v) { $this->foo = $v; return $this->foo; } }
$d = new DynChild; for ($i = 0; $i < 3; $i++) { var_dump($d->own("own$i"), $d->in("in$i")); } var_dump($d);
try { wr(new Dyn, 1); } catch (Error $e) { echo $e->getMessage(), "\n"; }
class Plain { public $bar; } $p = new Plain; for ($i = 0; $i < 2; $i++) var_dump(wr($p, $i));
class PG { function __get($n) { echo "__get $n\n"; return null; } function __set($n, $v) { echo "__set $n\n"; } } for ($i = 0; $i < 2; $i++) var_dump(wr(new PG, 1), rd(new PG));
$s = new stdClass; $ref = 1; $s->foo = &$ref; wr($s, 'through'); var_dump($ref); function rfoo($o) { return $o->foo; } var_dump(rfoo($s)); var_dump(rfoo(new stdClass));
$js = json_decode('{"foo":1,"bar":{"foo":2},"0":"zero"}'); var_dump(rfoo($js), rfoo($js->bar)); wr($js, 7); var_dump($js);
$s = new stdClass; $s->foo = new D('prop'); function setfoo($o, $v) { $o->foo = $v; echo "set\n"; } setfoo($s, 1); setfoo($s, new D('two')); setfoo($s, 2);
function over($o) { $o->foo = $o; $o->foo = null; } over($s); var_dump($s);
// destructuring
function ds($a) { [$x, $y] = $a; ['k' => $k, 3 => $three] = $a; return [$x, $y, $k, $three]; }
for ($i = 0; $i < 2; $i++) { var_dump(ds([1, 2, 'k' => 3, 3 => 4])); var_dump(ds([1])); var_dump(ds(null)); }
function dstr($a) { [$x] = $a; ['a' => $y] = $a; return [$x, $y]; } var_dump(dstr("abc"), dstr(5), dstr(new AA));
function dnest($rows) { foreach ($rows as ['id' => $id, 'tags' => [$first, , $third]]) echo "$id $first $third\n"; } dnest([['id' => 1, 'tags' => [1, 2, 3]], ['id' => 2, 'tags' => ['a', 'b', 'c']]]);
function dref() { $a = [1, [2, 3]]; [$x, [, &$y]] = $a; $y = 9; return $a; } var_dump(dref());
function dself($a) { [$a, $b] = $a; return [$a, $b]; } var_dump(dself([1, 2])); function dswap($a, $b) { [$a, $b] = [$b, $a]; return "$a$b"; } var_dump(dswap(1, 2));
$arr = ['1' => 'one', 'x' => ['y' => ['z' => 1]]]; $k = '1'; [$k => $v] = $arr; var_dump($v, $arr['x']['y']['z'], $arr['x']['q']['z'] ?? 'no', isset($arr['x']['y']['z']['w']));
--EXPECT--
get: int(1)
get missing: string(4) "none"
int: string(4) "none"

Deprecated: Implicit conversion from float 1.5 to int loses precision in test.php on line 7
float: string(4) "none"

Deprecated: Using null as an array offset is deprecated, use an empty string instead in test.php on line 7
null: string(4) "none"
bool: string(4) "none"
isset: bool(true)
isset n: bool(false)
isset missing: bool(false)
coalesce: int(1)
coalesce missing: string(1) "d"
empty: bool(true)
empty k: bool(false)
r: int(0)
nested: int(1)
nested isset: bool(false)
get: string(2) "1x"
get missing: string(4) "none"
int: string(4) "none"

Deprecated: Implicit conversion from float 1.5 to int loses precision in test.php on line 7
float: string(4) "none"

Deprecated: Using null as an array offset is deprecated, use an empty string instead in test.php on line 7
null: string(4) "none"
bool: string(4) "none"
isset: bool(true)
isset n: bool(false)
isset missing: bool(false)
coalesce: string(2) "1x"
coalesce missing: string(1) "d"
empty: bool(true)
empty k: bool(false)
r: int(2)
nested: int(1)
nested isset: bool(false)
get: string(3) "1xx"
get missing: string(4) "none"
int: string(4) "none"

Deprecated: Implicit conversion from float 1.5 to int loses precision in test.php on line 7
float: string(4) "app1"

Deprecated: Using null as an array offset is deprecated, use an empty string instead in test.php on line 7
null: string(4) "none"
bool: string(4) "app1"
isset: bool(true)
isset n: bool(false)
isset missing: bool(false)
coalesce: string(3) "1xx"
coalesce missing: string(1) "d"
empty: bool(true)
empty k: bool(false)
r: int(4)
nested: int(1)
nested isset: bool(false)
array(86) {
  [0]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [1]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(4) "nope"
  }
  [2]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    int(0)
  }
  [3]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    float(1.5)
  }
  [4]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    NULL
  }
  [5]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    bool(true)
  }
  [6]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [7]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "n"
  }
  [8]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "q"
  }
  [9]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [10]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [11]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "q"
  }
  [12]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "z"
  }
  [13]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "z"
  }
  [14]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [15]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [16]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "w"
  }
  [17]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    NULL
  }
  [18]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "v"
  }
  [19]=>
  array(2) {
    [0]=>
    string(5) "unset"
    [1]=>
    string(1) "w"
  }
  [20]=>
  array(2) {
    [0]=>
    string(5) "unset"
    [1]=>
    string(5) "never"
  }
  [21]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(3) "arr"
  }
  [22]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(3) "arr"
  }
  [23]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(3) "arr"
  }
  [24]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [25]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "k"
  }
  [26]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(3) "cnt"
  }
  [27]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(3) "cnt"
  }
  [28]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [29]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(4) "nope"
  }
  [30]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    int(1)
  }
  [31]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    float(1.5)
  }
  [32]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    NULL
  }
  [33]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    bool(true)
  }
  [34]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [35]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "n"
  }
  [36]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "q"
  }
  [37]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [38]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [39]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "q"
  }
  [40]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "z"
  }
  [41]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "z"
  }
  [42]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [43]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [44]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "w"
  }
  [45]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    NULL
  }
  [46]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "v"
  }
  [47]=>
  array(2) {
    [0]=>
    string(5) "unset"
    [1]=>
    string(1) "w"
  }
  [48]=>
  array(2) {
    [0]=>
    string(5) "unset"
    [1]=>
    string(5) "never"
  }
  [49]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(3) "arr"
  }
  [50]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(3) "arr"
  }
  [51]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(3) "arr"
  }
  [52]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [53]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "k"
  }
  [54]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(3) "cnt"
  }
  [55]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(3) "cnt"
  }
  [56]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(3) "cnt"
  }
  [57]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [58]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(4) "nope"
  }
  [59]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    int(2)
  }
  [60]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    float(1.5)
  }
  [61]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    NULL
  }
  [62]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    bool(true)
  }
  [63]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [64]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "n"
  }
  [65]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "q"
  }
  [66]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [67]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [68]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "q"
  }
  [69]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "z"
  }
  [70]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "z"
  }
  [71]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(1) "k"
  }
  [72]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [73]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "w"
  }
  [74]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    NULL
  }
  [75]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "v"
  }
  [76]=>
  array(2) {
    [0]=>
    string(5) "unset"
    [1]=>
    string(1) "w"
  }
  [77]=>
  array(2) {
    [0]=>
    string(5) "unset"
    [1]=>
    string(5) "never"
  }
  [78]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(3) "arr"
  }
  [79]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(3) "arr"
  }
  [80]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(3) "arr"
  }
  [81]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(1) "k"
  }
  [82]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(1) "k"
  }
  [83]=>
  array(2) {
    [0]=>
    string(6) "exists"
    [1]=>
    string(3) "cnt"
  }
  [84]=>
  array(2) {
    [0]=>
    string(3) "get"
    [1]=>
    string(3) "cnt"
  }
  [85]=>
  array(2) {
    [0]=>
    string(3) "set"
    [1]=>
    string(3) "cnt"
  }
}
array(9) {
  ["k"]=>
  string(4) "1xxx"
  ["n"]=>
  NULL
  ["z"]=>
  int(0)
  ["arr"]=>
  array(1) {
    ["x"]=>
    int(1)
  }
  [0]=>
  string(4) "app0"
  ["v"]=>
  int(4)
  ["cnt"]=>
  int(3)
  [1]=>
  string(4) "app1"
  [2]=>
  string(4) "app2"
}
integer
set 1
unset 1
string
set 'a'
unset 'a'
double
set 1.5
unset 1.5
NULL
set NULL
unset NULL
boolean
set true
unset true
array
set array (
  0 => 1,
)
unset array (
  0 => 1,
)
object
bool(true)
bool(false)
string(6) "string"
ABC
get a line 42
test.php(47): Thrower->offsetGet('a')
test.php(48): f1(Object(Thrower))
{main}
get a line 42
test.php(47): Thrower->offsetGet('a')
test.php(48): f1(Object(Thrower))
{main}
set b line 43
test.php(47): Thrower->offsetSet('b', Array)
test.php(48): f2(Object(Thrower))
{main}
set b line 43
test.php(47): Thrower->offsetSet('b', Array)
test.php(48): f2(Object(Thrower))
{main}
exists c line 44
test.php(47): Thrower->offsetExists('c')
test.php(48): f3(Object(Thrower))
{main}
exists c line 44
test.php(47): Thrower->offsetExists('c')
test.php(48): f3(Object(Thrower))
{main}
unset d line 45
test.php(47): Thrower->offsetUnset('d')
test.php(48): f4(Object(Thrower))
{main}
unset d line 45
test.php(47): Thrower->offsetUnset('d')
test.php(48): f4(Object(Thrower))
{main}
int(5)
bool(true)
bool(false)
int(3)
int(3)
gone
after

Warning: Undefined array key "missing" in test.php on line 50
NULL
array(5) {
  [0]=>
  int(1)
  [1]=>
  bool(true)
  [2]=>
  int(1)
  [3]=>
  bool(false)
  [4]=>
  int(1)
}
array(5) {
  [0]=>
  int(1)
  [1]=>
  bool(true)
  [2]=>
  int(1)
  [3]=>
  bool(false)
  [4]=>
  int(1)
}
array(5) {
  [0]=>
  int(1)
  [1]=>
  bool(true)
  [2]=>
  int(1)
  [3]=>
  bool(false)
  [4]=>
  int(1)
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
bool(true)
int(200)
bool(true)
bottom
string(1) "z"
string(5) "sub 1"
string(5) "sub 2"
string(5) "sub -"
bool(true)
bool(false)
int(1)
array(1) {
  [0]=>
  string(1) "x"
}
int(2)
int(5)
Din
replaced
Dkeep
int(1)
int(0)
array(4) {
  [0]=>
  int(0)
  [1]=>
  bool(true)
  [2]=>
  int(0)
  [3]=>
  bool(true)
}
int(0)
string(1) "c"
array(4) {
  [0]=>
  string(4) "null"
  [1]=>
  bool(true)
  [2]=>
  int(0)
  [3]=>
  bool(true)
}
int(1)
array(4) {
  [0]=>
  int(1)
  [1]=>
  bool(true)
  [2]=>
  int(1)
  [3]=>
  bool(false)
}
int(1)
string(1) "c"
array(4) {
  [0]=>
  string(4) "null"
  [1]=>
  bool(true)
  [2]=>
  int(1)
  [3]=>
  bool(true)
}
int(2)
array(4) {
  [0]=>
  int(2)
  [1]=>
  bool(true)
  [2]=>
  int(2)
  [3]=>
  bool(false)
}
int(2)
string(1) "c"
array(4) {
  [0]=>
  string(4) "null"
  [1]=>
  bool(true)
  [2]=>
  int(2)
  [3]=>
  bool(true)
}
string(4) "own0"
string(3) "in0"
string(4) "own1"
string(3) "in1"
string(4) "own2"
string(3) "in2"
object(DynChild)(2) {
  ["foo":"Dyn":private]=>
  string(3) "in2"
  ["foo"]=>
  string(4) "own2"
}
Cannot access private property Dyn::$foo

Deprecated: Creation of dynamic property Plain::$foo is deprecated in test.php on line 76
int(0)
int(1)
__set foo
__set bar
__get foo
__get foo
__get bar
NULL
array(4) {
  [0]=>
  string(4) "null"
  [1]=>
  bool(false)
  [2]=>
  string(1) "q"
  [3]=>
  bool(true)
}
__set foo
__set bar
__get foo
__get foo
__get bar
NULL
array(4) {
  [0]=>
  string(4) "null"
  [1]=>
  bool(false)
  [2]=>
  string(1) "q"
  [3]=>
  bool(true)
}
string(7) "through"
string(7) "through"

Warning: Undefined property: stdClass::$foo in test.php on line 85
NULL
int(1)
int(2)
object(stdClass)(3) {
  ["foo"]=>
  int(7)
  ["bar"]=>
  int(7)
  ["0"]=>
  string(4) "zero"
}
Dprop
set
set
Dtwo
set
object(stdClass)(1) {
  ["foo"]=>
  NULL
}
array(4) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
}

Warning: Undefined array key 1 in test.php on line 90

Warning: Undefined array key "k" in test.php on line 90

Warning: Undefined array key 3 in test.php on line 90
array(4) {
  [0]=>
  int(1)
  [1]=>
  NULL
  [2]=>
  NULL
  [3]=>
  NULL
}
array(4) {
  [0]=>
  NULL
  [1]=>
  NULL
  [2]=>
  NULL
  [3]=>
  NULL
}
array(4) {
  [0]=>
  int(1)
  [1]=>
  int(2)
  [2]=>
  int(3)
  [3]=>
  int(4)
}

Warning: Undefined array key 1 in test.php on line 90

Warning: Undefined array key "k" in test.php on line 90

Warning: Undefined array key 3 in test.php on line 90
array(4) {
  [0]=>
  int(1)
  [1]=>
  NULL
  [2]=>
  NULL
  [3]=>
  NULL
}
array(4) {
  [0]=>
  NULL
  [1]=>
  NULL
  [2]=>
  NULL
  [3]=>
  NULL
}

Warning: Cannot use string as array in test.php on line 92

Warning: Cannot use string as array in test.php on line 92

Warning: Cannot use int as array in test.php on line 92

Warning: Cannot use int as array in test.php on line 92
array(2) {
  [0]=>
  NULL
  [1]=>
  NULL
}
array(2) {
  [0]=>
  NULL
  [1]=>
  NULL
}
array(2) {
  [0]=>
  string(4) "none"
  [1]=>
  string(4) "none"
}
1 1 3
2 a c
array(2) {
  [0]=>
  int(1)
  [1]=>
  array(2) {
    [0]=>
    int(2)
    [1]=>
    int(9)
  }
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  int(2)
}
string(2) "21"
string(3) "one"
int(1)
string(2) "no"
bool(false)
