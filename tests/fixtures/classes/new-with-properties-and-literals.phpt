--TEST--
A constructor gets properties, elements and literals as PHP passes them, by value or by reference
--FILE--
<?php
// Constructor arguments that are in no variable: properties, elements and literals.
class Loud { function __construct(public string $n) {} function __destruct() { echo "~{$this->n} "; } }
class V {
    public function __construct(protected float $w, protected float $h, protected $u = null) {}
    public function withW(float $w): static { return new static($w, $this->h, $this->u); }
    public function withU($u): self { return new self($this->w, $this->h, $u); }
    public function lit(): static { return new static(1, 2.5, 'px'); }
    public function arr(): static { return new static(1, 2, [1, 'a' => []]); }
    public function flags(): static { return new static(1, 2, true); }
    public function show() { return get_class($this) . json_encode([$this->w, $this->h, $this->u]); }
}
class W extends V { public function up(): V { return parent::withW($this->h); } }
class P {
    protected $o; protected $s; public $rest;
    public function __construct($o, $s = 'default') { $this->o = $o; $this->s = $s; $this->rest = func_num_args(); }
    public function with($s): static { return new static($this->o, $s); }
    public function one(): static { return new static($this->s); }
    public static function make($o): static { return new static($o, 'none'); }
    public static function none(): static { return new static(null); }
    public function nested() { return new P(new P($this->o, 'inner'), $this->s); }
    public function show() { return get_class($this) . json_encode([$this->o instanceof P ? $this->o->show() : $this->o, $this->s, $this->rest]); }
}
class Q extends P {}
class RefFirst { public $v; function __construct(&$a, $b = 2) { $a++; $this->v = $a; } }
class RefSecond { public $v; function __construct($a, &$b) { $b .= 'x'; $this->v = $a; } }
class RefDefault { public $v; function __construct(&$a = 5) { $a++; $this->v = $a; } }
class Variadic { public $v; function __construct(...$all) { $this->v = $all; } }
class Typed { function __construct(public int $n, public ?string $s = null) {} }
class Throws { function __construct($a) { if ($a === 40) throw new Exception("at $a"); } }
class Hidden { private function __construct(public $a) {} static function make($a) { return new static($a); } static function lit() { return new self('hidden'); } }
class Maker {
    public $p = 1; public $text = 'text'; public $null = null; public $list = ['k' => 'v', 3 => 'three']; public int $unset; public $loud; public $float = 2.0; public $bad = 'word';
    private $magic = ['m' => 'magic'];
    function __get($n) { echo "[get $n]"; return $this->magic[$n] ?? null; }
    function refLocal($t) { $x = 0; for ($i = 0; $i < $t; $i++) { $o = new RefFirst($x); } return $x; }
    function refSecond($t) { $x = ''; for ($i = 0; $i < $t; $i++) { $o = new RefSecond($i, $x); } return strlen($x); }
    function refProp($t) { for ($i = 0; $i < $t; $i++) { $o = new RefFirst($this->p); } return $this->p; }
    function refElement($t) { $a = ['n' => 0]; for ($i = 0; $i < $t; $i++) { $o = new RefFirst($a['n']); } return $a; }
    function refDefault($t) { for ($i = 0; $i < $t; $i++) { $o = new RefDefault; } return $o->v; }
    function refUndefined($t) { for ($i = 0; $i < $t; $i++) { unset($new); $o = new RefFirst($new); } return $new; }
    function variadic($t) { for ($i = 0; $i < $t; $i++) { $o = new Variadic($this->text, 'lit', $i); } return $o->v; }
    function typed($t) { for ($i = 0; $i < $t; $i++) { $o = new Typed($this->float, $this->text); } return $o; }
    function typedNull($t) { for ($i = 0; $i < $t; $i++) { $o = new Typed(3, $this->null); } return $o; }
    function typedBad($t) { for ($i = 0; $i < $t; $i++) { if ($i === $t - 2) { $this->p = $this->bad; } $o = new Typed($this->p); } return $o; }
    function uninit($t) { for ($i = 0; $i < $t; $i++) { $o = new P($this->text, $this->unset); } return $o; }
    function magic($t) { for ($i = 0; $i < $t; $i++) { $o = new P($this->text, $this->m); } return $o->show(); }
    function element($t, $row) { for ($i = 0; $i < $t; $i++) { $o = new P($row[3], $row[1]); } return $o->show(); }
    function missing($t, $row) { for ($i = 0; $i < $t; $i++) { $o = new P($row[3], $row[$i]); } return $o->show(); }
    function throws($t) { for ($i = 0; $i < $t; $i++) { $this->p = $i; $o = new Throws($this->p); } return 'done'; }
    function tooFew($t) { for ($i = 0; $i < $t; $i++) { $o = new V(1.5); } return $o; }
    function loud($t) {
        for ($i = 0; $i < $t; $i++) { $this->loud = new Loud("l$i"); $o = new P($this->loud, 'x'); $this->loud = null; echo "made "; $o = null; echo "gone "; }
        return 'end';
    }
    function released($t) { for ($i = 0; $i < $t; $i++) { $o = new P($this->loud, 'x'); } $o = null; $this->loud = null; echo "released "; return 'end'; }
    function kept($t) { $list = []; for ($i = 0; $i < $t; $i++) { $o = new P($this->list, $this->text); } $this->list[] = 'later'; return $o->show(); }
}
function show($label, callable $f) {
    try { $r = $f(); $r = is_string($r) ? $r : json_encode($r); } catch (Throwable $e) { $r = get_class($e) . ': ' . preg_replace('/(called|passed) in \S+ on line/', '$1 on line', $e->getMessage()) . ' @' . $e->getLine() . ' ' . ($e->getTrace()[0]['class'] ?? '') . '::' . $e->getTrace()[0]['function']; }
    echo "$label: $r\n";
}
set_error_handler(function ($n, $m) { static $seen = 0; if ($seen++ < 5) echo "<$m> "; return true; });
function chain($v, $t) { for ($i = 0; $i < $t; $i++) { $x = $v->withW(4)->withU('u')->withW(5.5); $y = $v->lit(); $z = $v->arr(); $f = $v->flags(); } return [$x->show(), $y->show(), $z->show(), $f->show()]; }
function up($w, $t) { for ($i = 0; $i < $t; $i++) { $x = $w->up(); } return $x->show(); }
function made($t) { for ($i = 0; $i < $t; $i++) { $a = P::make($i); $b = Q::make($i); $c = Q::none(); $d = P::none(); $e = $b->with('b')->one(); $f = $b->nested(); } return [$a->show(), $b->show(), $c->show(), $d->show(), $e->show(), $f->show()]; }
function hidden($t) { for ($i = 0; $i < $t; $i++) { $a = Hidden::make($i); $b = Hidden::lit(); } return [$a, $b]; }
foreach ([2, 60] as $t) {
    show('V', fn() => chain(new V(1.0, 2.0), $t)); show('W', fn() => chain(new W(1.0, 2.0), $t)); show('up', fn() => up(new W(1.0, 2.0), $t));
    show('made', fn() => made($t)); show('hidden', fn() => hidden($t));
    foreach (['refLocal', 'refSecond', 'refProp', 'refElement', 'refDefault', 'refUndefined', 'variadic', 'typed', 'typedNull', 'typedBad', 'uninit', 'magic', 'throws', 'tooFew', 'loud', 'kept'] as $m) show($m, fn() => (new Maker)->$m($t));
    show('released', function () use ($t) { $m = new Maker; $m->loud = new Loud('before'); return $m->released($t); });
    show('element', fn() => (new Maker)->element($t, ['a', 'b', 'c', 'd'])); show('missing', fn() => (new Maker)->missing($t, ['a', 'b', 'c', 'd']));
}
?>
--EXPECT--
V: ["V[5.5,2,\"u\"]","V[1,2.5,\"px\"]","V[1,2,{\"0\":1,\"a\":[]}]","V[1,2,true]"]
W: ["V[5.5,2,\"u\"]","W[1,2.5,\"px\"]","W[1,2,{\"0\":1,\"a\":[]}]","W[1,2,true]"]
up: W[2,2,null]
made: ["P[1,\"none\",2]","Q[1,\"none\",2]","Q[null,\"default\",1]","P[null,\"default\",1]","Q[\"b\",\"default\",1]","P[\"P[1,\\\"inner\\\",2]\",\"none\",2]"]
hidden: [{"a":1},{"a":"hidden"}]
refLocal: 2
refSecond: 2
refProp: 3
refElement: {"n":2}
refDefault: 6
refUndefined: 1
variadic: ["text","lit",1]
typed: {"n":2,"s":"text"}
typedNull: {"n":3,"s":null}
typedBad: TypeError: Typed::__construct(): Argument #1 ($n) must be of type int, string given, called on line 45 @29 Typed::__construct
uninit: Error: Typed property Maker::$unset must not be accessed before initialization @46 Maker::uninit
[get m][get m]magic: P["text","magic",2]
throws: done
tooFew: ArgumentCountError: Too few arguments to function V::__construct(), 1 passed on line 51 and at least 2 expected @5 V::__construct
made ~l0 gone made ~l1 gone loud: end
kept: P[{"k":"v","3":"three"},"text",2]
~before released released: end
element: P["d","b",2]
missing: P["d","b",2]
V: ["V[5.5,2,\"u\"]","V[1,2.5,\"px\"]","V[1,2,{\"0\":1,\"a\":[]}]","V[1,2,true]"]
W: ["V[5.5,2,\"u\"]","W[1,2.5,\"px\"]","W[1,2,{\"0\":1,\"a\":[]}]","W[1,2,true]"]
up: W[2,2,null]
made: ["P[59,\"none\",2]","Q[59,\"none\",2]","Q[null,\"default\",1]","P[null,\"default\",1]","Q[\"b\",\"default\",1]","P[\"P[59,\\\"inner\\\",2]\",\"none\",2]"]
hidden: [{"a":59},{"a":"hidden"}]
refLocal: 60
refSecond: 60
refProp: 61
refElement: {"n":60}
refDefault: 6
refUndefined: 1
variadic: ["text","lit",59]
typed: {"n":2,"s":"text"}
typedNull: {"n":3,"s":null}
typedBad: TypeError: Typed::__construct(): Argument #1 ($n) must be of type int, string given, called on line 45 @29 Typed::__construct
uninit: Error: Typed property Maker::$unset must not be accessed before initialization @46 Maker::uninit
[get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m][get m]magic: P["text","magic",2]
throws: Exception: at 40 @30 Throws::__construct
tooFew: ArgumentCountError: Too few arguments to function V::__construct(), 1 passed on line 51 and at least 2 expected @5 V::__construct
made ~l0 gone made ~l1 gone made ~l2 gone made ~l3 gone made ~l4 gone made ~l5 gone made ~l6 gone made ~l7 gone made ~l8 gone made ~l9 gone made ~l10 gone made ~l11 gone made ~l12 gone made ~l13 gone made ~l14 gone made ~l15 gone made ~l16 gone made ~l17 gone made ~l18 gone made ~l19 gone made ~l20 gone made ~l21 gone made ~l22 gone made ~l23 gone made ~l24 gone made ~l25 gone made ~l26 gone made ~l27 gone made ~l28 gone made ~l29 gone made ~l30 gone made ~l31 gone made ~l32 gone made ~l33 gone made ~l34 gone made ~l35 gone made ~l36 gone made ~l37 gone made ~l38 gone made ~l39 gone made ~l40 gone made ~l41 gone made ~l42 gone made ~l43 gone made ~l44 gone made ~l45 gone made ~l46 gone made ~l47 gone made ~l48 gone made ~l49 gone made ~l50 gone made ~l51 gone made ~l52 gone made ~l53 gone made ~l54 gone made ~l55 gone made ~l56 gone made ~l57 gone made ~l58 gone made ~l59 gone loud: end
kept: P[{"k":"v","3":"three"},"text",2]
~before released released: end
element: P["d","b",2]
<Undefined array key 4> <Undefined array key 5> <Undefined array key 6> <Undefined array key 7> <Undefined array key 8> missing: P["d",null,2]
