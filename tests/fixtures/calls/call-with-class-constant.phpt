--TEST--
A class constant as the argument of a call
--FILE--
<?php
// A class constant as the argument of a call.
set_error_handler(function ($n, $m, $f, $l) { echo "{E$n:$m@$l} "; return true; });
spl_autoload_register(function ($c) { echo "[load $c] "; if ($c === 'Lazy') { eval('class Lazy { const V = "lazy"; const W = self::V . "!"; }'); } });
function note($x) { echo "<$x>"; return $x; }
enum E: string { case A = 'a'; case B = 'b'; const D = self::B; const N = 7; }
abstract class Bad { const DIV = 1 % 0; const OK = 3; }
interface I { const FROM_I = 'i'; }
class P implements I { const X = 1; const ARR = ['a' => [1, 2], 'b' => self::X]; const EXPR = self::X * 10 + 2; protected const PROT = 'prot'; private const PRIV = 'P-priv'; const S = 'ps'; const F = 1.5; const NUL = null; const OBJ = E::A;
  #[Deprecated('old one')] const OLD = 'old'; const TYPED = 'str'; const int TI = 5;
  public $log = []; public function m($a = 'none') { return $a; } public function i(int $a) { return $a; } public function s(string $a) { return $a; } public function e(E $e) { return $e->name; } public function r(&$a) { $a = 'set'; return $a; } public function ar(array $a) { $a['z'] = 1; return $a; }
  public function two($a, $b) { return [$a, $b]; } public function va(...$a) { return $a; } public static function st($a) { return $a; } public function n(?string $a) { return $a; }
  public function own() { return [$this->m(self::PRIV), $this->m(static::PRIV_ ?? 0)]; }
  public function priv() { return [$this->m(self::PRIV), $this->m(self::PROT), $this->m(static::X), $this->m(self::X)]; }
  public function late() { return [$this->two(static::S, self::S), self::st(static::S), $this->m(static::class)]; } }
class C extends P { const X = 2; const S = 'cs'; private const PRIV = 'C-priv'; public function par() { return [$this->two(parent::X, self::X), $this->m(parent::PROT), $this->m(static::S)]; } public function clo() { $f = function () { return $this->two(self::S, static::S); }; return [$f(), Closure::bind($f, $this, P::class)()]; } }
class Late extends C { const S = 'late'; public $m; public function __construct($m = P::X) { $this->m = $m; } }
trait T { const TC = 'tc'; public function t($o) { return $o->two(self::TC, self::class); } } class U { use T; const Q = 1; } class V { use T; }
$p = new P; $c = new C; $l = new Late;
$cases = ['x' => fn() => $p->m(P::X), 'arr' => fn() => $p->ar(P::ARR), 'arr intact' => fn() => P::ARR, 'expr' => fn() => $p->m(P::EXPR), 'expr child' => fn() => $p->m(C::EXPR), 'iface' => fn() => $p->m(C::FROM_I), 'float' => fn() => $p->i(P::F), 'nul' => fn() => $p->i(P::NUL), 'nul ok' => fn() => $p->n(P::NUL),
 'prot' => fn() => $p->m(P::PROT), 'priv' => fn() => $p->m(P::PRIV), 'enum' => fn() => $p->e(E::A), 'enum const' => fn() => $p->e(E::D), 'enum n' => fn() => $p->i(E::N), 'enum obj' => fn() => $p->e(P::OBJ), 'enum bad' => fn() => $p->e(P::X), 'enum none' => fn() => $p->e(E::Z),
 'old' => fn() => $p->m(P::OLD), 'old two' => fn() => $p->two(note('first'), P::OLD), 'none' => fn() => $p->m(P::NOPE), 'none first' => fn() => $p->two(P::NOPE, note('never')), 'no class' => fn() => $p->m(Gone::X), 'no class 2nd' => fn() => $p->two(note('before'), Gone::X),
 'lazy' => fn() => $p->two(note('pre'), Lazy::V), 'lazy expr' => fn() => $p->m(Lazy::W), 'by ref' => fn() => $p->r(P::X), 'to int' => fn() => $p->i(P::TYPED), 'to string' => fn() => $p->s(P::TI), 'two' => fn() => $p->two(P::X, C::X), 'va' => fn() => $p->va(P::X, C::X, E::A, P::ARR), 'extra' => fn() => $p->m(P::X, C::X),
 'static' => fn() => P::st(C::S), 'named' => fn() => $p->two(b: P::X, a: C::X), 'spread' => fn() => $p->va(...P::ARR['a']), 'new' => fn() => (new Late(C::S))->m, 'new def' => fn() => (new Late)->m, 'func' => fn() => note(P::S), 'builtin' => fn() => strlen(P::S), 'ti' => fn() => $p->i(P::TI),
 'inside' => fn() => $p->priv(), 'inside c' => fn() => $c->priv(), 'late' => fn() => [$p->late(), $c->late(), $l->late()], 'par' => fn() => [$c->par(), $l->par()], 'clo' => fn() => [$c->clo(), $l->clo()], 'trait' => fn() => [(new U)->t($p), (new V)->t($p)], 'undefined m' => fn() => $p->nope(P::X), 'undefined both' => fn() => $p->nope(P::NOPE), 'own' => fn() => $p->own(), 'null recv' => fn() => $p->log['q']?->m(P::NOPE)];
for ($k = 0; $k < 2; $k++) foreach ($cases as $n => $f) { echo "$n: "; try { echo json_encode($f()), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', preg_replace('~ (called|passed)? ?in /\S+~', '', $e->getMessage()), ' @', $e->getLine(), ' ', count($e->getTrace()), "\n"; } }
for ($i = 0; $i < 300; $i++) { $s = $p->two(P::ARR, C::S); $q = $c->late(); } echo json_encode([$s, $q]), "\n";
--EXPECT--
x: 1
arr: {"a":[1,2],"b":1,"z":1}
arr intact: {"a":[1,2],"b":1}
expr: 12
expr child: 12
iface: "i"
float: {E8192:Implicit conversion from float 1.5 to int loses precision@11} 1
nul: TypeError P::i(): Argument #1 ($a) must be of type int, null given, on line 20 @11 2
nul ok: null
prot: Error Cannot access protected constant P::PROT @21 1
priv: Error Cannot access private constant P::PRIV @21 1
enum: "A"
enum const: "B"
enum n: 7
enum obj: "A"
enum bad: TypeError P::e(): Argument #1 ($e) must be of type E, int given, on line 21 @11 2
enum none: Error Undefined constant E::Z @21 1
old: {E16384:Constant P::OLD is deprecated, old one@22} "old"
old two: <first>{E16384:Constant P::OLD is deprecated, old one@22} ["first","old"]
none: Error Undefined constant P::NOPE @22 1
none first: Error Undefined constant P::NOPE @22 1
no class: [load Gone] Error Class "Gone" not found @22 1
no class 2nd: <before>[load Gone] Error Class "Gone" not found @22 1
lazy: <pre>[load Lazy] ["pre","lazy"]
lazy expr: "lazy!"
by ref: Error P::r(): Argument #1 ($a) could not be passed by reference @23 1
to int: TypeError P::i(): Argument #1 ($a) must be of type int, string given, on line 23 @11 2
to string: "5"
two: [1,2]
va: [1,2,"a",{"a":[1,2],"b":1}]
extra: 1
static: "cs"
named: [2,1]
spread: [1,2]
new: "cs"
new def: 1
func: <ps>"ps"
builtin: 2
ti: 5
inside: ["P-priv","prot",1,1]
inside c: ["P-priv","prot",2,1]
late: [[["ps","ps"],"ps","P"],[["cs","ps"],"cs","C"],[["late","ps"],"late","Late"]]
par: [[[1,2],"prot","cs"],[[1,2],"prot","late"]]
clo: [[["cs","cs"],["ps","cs"]],[["cs","late"],["ps","late"]]]
trait: [["tc","U"],["tc","V"]]
undefined m: Error Call to undefined method P::nope() @25 1
undefined both: Error Call to undefined method P::nope() @25 1
own: Error Undefined constant P::PRIV_ @13 2
null recv: {E2:Undefined array key "q"@25} null
x: 1
arr: {"a":[1,2],"b":1,"z":1}
arr intact: {"a":[1,2],"b":1}
expr: 12
expr child: 12
iface: "i"
float: {E8192:Implicit conversion from float 1.5 to int loses precision@11} 1
nul: TypeError P::i(): Argument #1 ($a) must be of type int, null given, on line 20 @11 2
nul ok: null
prot: Error Cannot access protected constant P::PROT @21 1
priv: Error Cannot access private constant P::PRIV @21 1
enum: "A"
enum const: "B"
enum n: 7
enum obj: "A"
enum bad: TypeError P::e(): Argument #1 ($e) must be of type E, int given, on line 21 @11 2
enum none: Error Undefined constant E::Z @21 1
old: {E16384:Constant P::OLD is deprecated, old one@22} "old"
old two: <first>{E16384:Constant P::OLD is deprecated, old one@22} ["first","old"]
none: Error Undefined constant P::NOPE @22 1
none first: Error Undefined constant P::NOPE @22 1
no class: [load Gone] Error Class "Gone" not found @22 1
no class 2nd: <before>[load Gone] Error Class "Gone" not found @22 1
lazy: <pre>["pre","lazy"]
lazy expr: "lazy!"
by ref: Error P::r(): Argument #1 ($a) could not be passed by reference @23 1
to int: TypeError P::i(): Argument #1 ($a) must be of type int, string given, on line 23 @11 2
to string: "5"
two: [1,2]
va: [1,2,"a",{"a":[1,2],"b":1}]
extra: 1
static: "cs"
named: [2,1]
spread: [1,2]
new: "cs"
new def: 1
func: <ps>"ps"
builtin: 2
ti: 5
inside: ["P-priv","prot",1,1]
inside c: ["P-priv","prot",2,1]
late: [[["ps","ps"],"ps","P"],[["cs","ps"],"cs","C"],[["late","ps"],"late","Late"]]
par: [[[1,2],"prot","cs"],[[1,2],"prot","late"]]
clo: [[["cs","cs"],["ps","cs"]],[["cs","late"],["ps","late"]]]
trait: [["tc","U"],["tc","V"]]
undefined m: Error Call to undefined method P::nope() @25 1
undefined both: Error Call to undefined method P::nope() @25 1
own: Error Undefined constant P::PRIV_ @13 2
null recv: {E2:Undefined array key "q"@25} null
[[{"a":[1,2],"b":1},"cs"],[["cs","ps"],"cs","C"]]
