--TEST--
Elements of array properties are read as PHP reads them, whatever the property holds
--FILE--
<?php
// Elements of array properties, read in every mode, and what must not take the direct way.
class Loud { function __construct(public string $n) {} function __destruct() { echo "~{$this->n} "; } }
class Key { function __toString(): string { echo "[toString]"; return 'a'; } }
class Bag implements ArrayAccess {
    function offsetExists(mixed $o): bool { echo "[exists ", json_encode($o), "]"; return $o !== 'no'; }
    function offsetGet(mixed $o): mixed { echo "[get ", json_encode($o), "]"; return $o === 'null' ? null : ['a' => "bag-$o"]; }
    function offsetSet(mixed $o, mixed $v): void {}
    function offsetUnset(mixed $o): void {}
}
class Base {
    private array $hidden = ['a' => 'base-hidden'];
    protected array $items = ['a' => 1, 'n' => null, 'f' => false, 'z' => 0, '5' => 'five', '' => 'empty',
        'deep' => ['a' => ['b' => 'c'], 'n' => null, 's' => 'text']];
    public $none = null;
    public $text = 'word';
    public $int = 7;
    public $any;
    public array $unset;
    public ?array $maybe;
    public static $shared = ['a' => 'static'];
    function has($k) { return isset($this->items[$k]); }
    function has2($k, $l) { return isset($this->items[$k][$l]); }
    function get($k) { return $this->items[$k] ?? 'default'; }
    function get2($k, $l) { return $this->items[$k][$l] ?? 'default'; }
    function get3($k, $l, $m) { return $this->items[$k][$l][$m] ?? 'default'; }
    function lost($k) { return [isset($this->items[$k][$undefined]), $this->items[$k][$undefined] ?? 'default', isset($this->items[$undefined])]; }
    function void($k) { return empty($this->items[$k]); }
    function plain($k) { return $this->items[$k]; }
    function plain2($k, $l) { return $this->items[$k][$l]; }
    function branch($k) { if (isset($this->items[$k])) { return 'yes'; } return 'no'; }
    function either($k) { return isset($this->items[$k]) || isset($this->any[$k]) || isset($this->none[$k]); }
    function negated($k) { return !isset($this->items[$k]) && !isset($this->any[$k]); }
    function value($k) { $x = $this->items[$k] ?? null; return $x; }
    function hiddenBase($k) { return $this->hidden[$k] ?? 'none'; }
    function hiddenOf($o, $k) { return $o->hidden[$k] ?? 'none'; }
    function setAny($v) { $this->any = $v; return $this; }
    function any($k) { return [isset($this->any[$k]), $this->any[$k] ?? 'default', empty($this->any[$k])]; }
    function any2($k, $l) { return [isset($this->any[$k][$l]), $this->any[$k][$l] ?? 'default']; }
    function bind(&$r) { $this->items = &$r; return $this; }
    function bindIn(&$r) { $this->items['ref'] = &$r; return $this; }
    function unsetItems() { unset($this->items); return $this; }
    function uninit($k) { return [isset($this->unset[$k]), $this->unset[$k] ?? 'default', $this->maybe[$k] ?? 'default']; }
    function uninitPlain($k) { return $this->unset[$k]; }
    function scalars($k) { return [isset($this->text[$k]), $this->text[$k] ?? 'default', isset($this->int[$k]), isset($this->none[$k])]; }
    static function stat($k) { return isset(static::$shared[$k]) ? static::$shared[$k] : 'none'; }
    static function late() { return new static; }
}
class Child extends Base {
    private array $hidden = ['a' => 'child-hidden'];
    protected array $items = ['a' => 'child', 'deep' => ['a' => 'x']];
    public static $shared = ['a' => 'child-static'];
    function hiddenChild($k) { return $this->hidden[$k] ?? 'none'; }
}
class Magic {
    private $secret = ['a' => 'secret'];
    protected $data = ['a' => 1, 'n' => null];
    function __isset($n) { echo "[isset $n]"; return $n !== 'gone'; }
    function __get($n) { echo "[get $n]"; return $this->data; }
    function unsetSecret() { unset($this->secret); }
    function own($k) { return [isset($this->secret[$k]), $this->secret[$k] ?? 'default']; }
}
class Hooked {
    public array $list = ['a' => 1] { get { echo "[hook]"; return $this->list + ['h' => 'hooked']; } }
    public array $virtual { get { echo "[virtual]"; return ['a' => 'v']; } }
    function look($k) { return [isset($this->list[$k]), $this->list[$k] ?? 'default', isset($this->virtual[$k])]; }
}
#[AllowDynamicProperties] class Dynamic { function look($k) { return [isset($this->free[$k]), $this->free[$k] ?? 'default']; } }
function outside($o, $k) { return [isset($o->items[$k]), isset($o->any[$k]), isset($o->secret[$k]), $o->secret[$k] ?? 'default']; }
function show($label, callable $f) {
    for ($i = 0; $i < 3; $i++) {
        try { $r = json_encode($f()); } catch (Throwable $e) { $r = get_class($e) . ': ' . $e->getMessage(); }
        echo $i === 0 || $r !== $last ? "$label: $r\n" : '', ''; $last = $r;
    }
}
set_error_handler(function ($n, $m) { echo "<$m> "; return true; });
$keys = ['a', 'n', 'f', 'z', 5, '5', '', null, 'missing', 1.0, 5.7, true, 'deep', new Key, [1], STDERR];
foreach ([new Base, new Child, Child::late()] as $n => $o) {
    foreach ($keys as $i => $k) {
        foreach (['has', 'get', 'void', 'plain', 'branch', 'either', 'negated', 'value'] as $m) show("$n $m $i", fn() => $o->$m($k));
    }
    foreach ([['deep', 'a'], ['deep', 'n'], ['deep', 's'], ['a', 'a'], ['n', 'x'], ['missing', 'x'], ['missing', [1]], ['n', new stdClass], ['deep', 5.5]] as $i => [$k, $l]) {
        foreach (['has2', 'get2', 'plain2'] as $m) show("$n $m $i", fn() => $o->$m($k, $l));
        show("$n get3 $i", fn() => $o->get3($k, $l, 'b'));
    }
    foreach (['deep', 'missing', 'n'] as $k) show("$n lost $k", fn() => $o->lost($k));
    show("$n private", fn() => [$o->hiddenBase('a'), $o->hiddenOf(new Child, 'a'), $o->hiddenOf(new Base, 'a')]);
    show("$n uninit", fn() => $o->uninit('a'));
    show("$n uninitPlain", fn() => $o->uninitPlain('a'));
    foreach ([0, 9, '1', 'x', -1] as $k) show("$n scalars $k", fn() => $o->scalars($k));
    show("$n outside", fn() => outside($o, 'a'));
}
show('child private', fn() => (new Child)->hiddenChild('a'));
show('static', fn() => [Base::stat('a'), Child::stat('a'), Child::stat('q')]);
foreach (['array' => ['a' => ['b' => 1]], 'bag' => new Bag, 'object' => new ArrayObject(['a' => ['b' => 2]]), 'null' => null, 'text' => 'abc', 'false' => false] as $n => $v) {
    $o = (new Base)->setAny($v);
    foreach (['a', 'no', 'null', 0] as $k) { show("any $n $k", fn() => $o->any($k)); show("any2 $n $k", fn() => $o->any2($k, 'a')); }
}
$r = ['a' => 'by-ref', 'n' => null]; $o = (new Base)->bind($r);
show('bound', fn() => [$o->has('a'), $o->has('n'), $o->get('a'), $o->plain('a'), $o->has2('a', 0)]);
$r = []; show('bound empty', fn() => [$o->has('a'), $o->get('a')]);
$in = ['x' => 'inner']; $o = (new Base)->bindIn($in);
show('element ref', fn() => [$o->has('ref'), $o->get('ref'), $o->get2('ref', 'x'), $o->has2('ref', 'q')]);
$in = null; show('element ref null', fn() => [$o->has('ref'), $o->get('ref'), $o->has2('ref', 'q')]);
$o = (new Base)->unsetItems(); show('unset typed', fn() => [$o->has('a'), $o->get('a')]); show('unset plain', fn() => $o->plain('a'));
$m = new Magic; show('magic own', fn() => $m->own('a')); show('magic outside', fn() => outside($m, 'a'));
$m->unsetSecret(); show('magic unset', fn() => $m->own('a')); show('magic unset n', fn() => $m->own('n'));
show('hooks', fn() => (new Hooked)->look('a')); show('hooks h', fn() => (new Hooked)->look('h'));
$d = new Dynamic; show('dynamic none', fn() => $d->look('a')); $d->free = ['a' => 1]; show('dynamic', fn() => $d->look('a')); unset($d->free); show('dynamic gone', fn() => $d->look('a'));
$lazy = (new ReflectionClass(Base::class))->newLazyGhost(function ($o) { echo "[init]"; });
show('lazy', fn() => [$lazy->has('a'), $lazy->get('a')]);
$proxy = (new ReflectionClass(Child::class))->newLazyProxy(function ($o) { echo "[proxy]"; return new Child; });
show('proxy', fn() => [$proxy->has('a'), $proxy->get('a')]);
$f = function ($k) { return [isset($this->items[$k]), $this->items[$k] ?? 'default', isset($this->hidden[$k])]; };
foreach ([new Base, new Child] as $o) foreach ([Base::class, Child::class] as $scope) show("closure " . get_class($o) . " $scope", fn() => Closure::bind($f, $o, $scope)('a'));
show('closure unscoped', fn() => Closure::bind($f, new Base, null)('a'));
function loud() { $b = (new Base)->setAny(['x' => new Loud('kept')]); $t = $b->any('x'); echo "read "; $b->setAny(['x' => new Loud('next')]); echo "set "; unset($t); echo "gone "; }
loud(); echo "\n";
?>
--EXPECT--
0 has 0: true
0 get 0: 1
0 void 0: false
0 plain 0: 1
0 branch 0: "yes"
0 either 0: true
0 negated 0: false
0 value 0: 1
0 has 1: false
0 get 1: "default"
0 void 1: true
0 plain 1: null
0 branch 1: "no"
0 either 1: false
0 negated 1: true
0 value 1: null
0 has 2: true
0 get 2: false
0 void 2: true
0 plain 2: false
0 branch 2: "yes"
0 either 2: true
0 negated 2: false
0 value 2: false
0 has 3: true
0 get 3: 0
0 void 3: true
0 plain 3: 0
0 branch 3: "yes"
0 either 3: true
0 negated 3: false
0 value 3: 0
0 has 4: true
0 get 4: "five"
0 void 4: false
0 plain 4: "five"
0 branch 4: "yes"
0 either 4: true
0 negated 4: false
0 value 4: "five"
0 has 5: true
0 get 5: "five"
0 void 5: false
0 plain 5: "five"
0 branch 5: "yes"
0 either 5: true
0 negated 5: false
0 value 5: "five"
0 has 6: true
0 get 6: "empty"
0 void 6: false
0 plain 6: "empty"
0 branch 6: "yes"
0 either 6: true
0 negated 6: false
0 value 6: "empty"
<Using null as an array offset is deprecated, use an empty string instead> 0 has 7: true
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 0 get 7: "empty"
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 0 void 7: false
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 0 plain 7: "empty"
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 0 branch 7: "yes"
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 0 either 7: true
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 0 negated 7: false
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 0 value 7: "empty"
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 0 has 8: false
0 get 8: "default"
0 void 8: true
<Undefined array key "missing"> 0 plain 8: null
<Undefined array key "missing"> <Undefined array key "missing"> 0 branch 8: "no"
0 either 8: false
0 negated 8: true
0 value 8: null
0 has 9: false
0 get 9: "default"
0 void 9: true
<Undefined array key 1> 0 plain 9: null
<Undefined array key 1> <Undefined array key 1> 0 branch 9: "no"
0 either 9: false
0 negated 9: true
0 value 9: null
<Implicit conversion from float 5.7 to int loses precision> 0 has 10: true
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 0 get 10: "five"
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 0 void 10: false
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 0 plain 10: "five"
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 0 branch 10: "yes"
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 0 either 10: true
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 0 negated 10: false
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 0 value 10: "five"
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 0 has 11: false
0 get 11: "default"
0 void 11: true
<Undefined array key 1> 0 plain 11: null
<Undefined array key 1> <Undefined array key 1> 0 branch 11: "no"
0 either 11: false
0 negated 11: true
0 value 11: null
0 has 12: true
0 get 12: {"a":{"b":"c"},"n":null,"s":"text"}
0 void 12: false
0 plain 12: {"a":{"b":"c"},"n":null,"s":"text"}
0 branch 12: "yes"
0 either 12: true
0 negated 12: false
0 value 12: {"a":{"b":"c"},"n":null,"s":"text"}
0 has 13: TypeError: Cannot access offset of type Key in isset or empty
0 get 13: TypeError: Cannot access offset of type Key on array
0 void 13: TypeError: Cannot access offset of type Key in isset or empty
0 plain 13: TypeError: Cannot access offset of type Key on array
0 branch 13: TypeError: Cannot access offset of type Key in isset or empty
0 either 13: TypeError: Cannot access offset of type Key in isset or empty
0 negated 13: TypeError: Cannot access offset of type Key in isset or empty
0 value 13: TypeError: Cannot access offset of type Key on array
0 has 14: TypeError: Cannot access offset of type array in isset or empty
0 get 14: TypeError: Cannot access offset of type array on array
0 void 14: TypeError: Cannot access offset of type array in isset or empty
0 plain 14: TypeError: Cannot access offset of type array on array
0 branch 14: TypeError: Cannot access offset of type array in isset or empty
0 either 14: TypeError: Cannot access offset of type array in isset or empty
0 negated 14: TypeError: Cannot access offset of type array in isset or empty
0 value 14: TypeError: Cannot access offset of type array on array
<Resource ID#3 used as offset, casting to integer (3)> 0 has 15: false
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 0 get 15: "default"
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 0 void 15: true
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> 0 plain 15: null
<Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> <Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> <Resource ID#3 used as offset, casting to integer (3)> 0 branch 15: "no"
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 0 either 15: false
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 0 negated 15: true
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 0 value 15: null
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 0 has2 0: true
0 get2 0: {"b":"c"}
0 plain2 0: {"b":"c"}
0 get3 0: "c"
0 has2 1: false
0 get2 1: "default"
0 plain2 1: null
0 get3 1: "default"
0 has2 2: true
0 get2 2: "text"
0 plain2 2: "text"
0 get3 2: "default"
0 has2 3: false
0 get2 3: "default"
<Trying to access array offset on int> 0 plain2 3: null
<Trying to access array offset on int> <Trying to access array offset on int> 0 get3 3: "default"
0 has2 4: false
0 get2 4: "default"
<Trying to access array offset on null> 0 plain2 4: null
<Trying to access array offset on null> <Trying to access array offset on null> 0 get3 4: "default"
0 has2 5: false
0 get2 5: "default"
<Undefined array key "missing"> <Trying to access array offset on null> 0 plain2 5: null
<Undefined array key "missing"> <Trying to access array offset on null> <Undefined array key "missing"> <Trying to access array offset on null> 0 get3 5: "default"
0 has2 6: false
0 get2 6: "default"
<Undefined array key "missing"> <Trying to access array offset on null> 0 plain2 6: null
<Undefined array key "missing"> <Trying to access array offset on null> <Undefined array key "missing"> <Trying to access array offset on null> 0 get3 6: "default"
0 has2 7: false
0 get2 7: "default"
<Trying to access array offset on null> 0 plain2 7: null
<Trying to access array offset on null> <Trying to access array offset on null> 0 get3 7: "default"
<Implicit conversion from float 5.5 to int loses precision> 0 has2 8: false
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> 0 get2 8: "default"
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> 0 plain2 8: null
<Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.5 to int loses precision> 0 get3 8: "default"
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 0 lost deep: [false,"default",true]
<Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 0 lost missing: [false,"default",true]
<Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 0 lost n: [false,"default",true]
<Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 0 private: ["base-hidden","base-hidden","base-hidden"]
0 uninit: [false,"default","default"]
0 uninitPlain: Error: Typed property Base::$unset must not be accessed before initialization
0 scalars 0: [true,"w",false,false]
0 scalars 9: [false,"default",false,false]
0 scalars 1: [true,"o",false,false]
0 scalars x: [false,"default",false,false]
0 scalars -1: [true,"d",false,false]
0 outside: [false,false,false,"default"]
1 has 0: true
1 get 0: "child"
1 void 0: false
1 plain 0: "child"
1 branch 0: "yes"
1 either 0: true
1 negated 0: false
1 value 0: "child"
1 has 1: false
1 get 1: "default"
1 void 1: true
<Undefined array key "n"> 1 plain 1: null
<Undefined array key "n"> <Undefined array key "n"> 1 branch 1: "no"
1 either 1: false
1 negated 1: true
1 value 1: null
1 has 2: false
1 get 2: "default"
1 void 2: true
<Undefined array key "f"> 1 plain 2: null
<Undefined array key "f"> <Undefined array key "f"> 1 branch 2: "no"
1 either 2: false
1 negated 2: true
1 value 2: null
1 has 3: false
1 get 3: "default"
1 void 3: true
<Undefined array key "z"> 1 plain 3: null
<Undefined array key "z"> <Undefined array key "z"> 1 branch 3: "no"
1 either 3: false
1 negated 3: true
1 value 3: null
1 has 4: false
1 get 4: "default"
1 void 4: true
<Undefined array key 5> 1 plain 4: null
<Undefined array key 5> <Undefined array key 5> 1 branch 4: "no"
1 either 4: false
1 negated 4: true
1 value 4: null
1 has 5: false
1 get 5: "default"
1 void 5: true
<Undefined array key 5> 1 plain 5: null
<Undefined array key 5> <Undefined array key 5> 1 branch 5: "no"
1 either 5: false
1 negated 5: true
1 value 5: null
1 has 6: false
1 get 6: "default"
1 void 6: true
<Undefined array key ""> 1 plain 6: null
<Undefined array key ""> <Undefined array key ""> 1 branch 6: "no"
1 either 6: false
1 negated 6: true
1 value 6: null
<Using null as an array offset is deprecated, use an empty string instead> 1 has 7: false
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 1 get 7: "default"
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 1 void 7: true
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> 1 plain 7: null
<Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> <Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> <Using null as an array offset is deprecated, use an empty string instead> 1 branch 7: "no"
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 1 either 7: false
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 1 negated 7: true
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 1 value 7: null
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 1 has 8: false
1 get 8: "default"
1 void 8: true
<Undefined array key "missing"> 1 plain 8: null
<Undefined array key "missing"> <Undefined array key "missing"> 1 branch 8: "no"
1 either 8: false
1 negated 8: true
1 value 8: null
1 has 9: false
1 get 9: "default"
1 void 9: true
<Undefined array key 1> 1 plain 9: null
<Undefined array key 1> <Undefined array key 1> 1 branch 9: "no"
1 either 9: false
1 negated 9: true
1 value 9: null
<Implicit conversion from float 5.7 to int loses precision> 1 has 10: false
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 1 get 10: "default"
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 1 void 10: true
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Undefined array key 5> 1 plain 10: null
<Implicit conversion from float 5.7 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.7 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.7 to int loses precision> 1 branch 10: "no"
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 1 either 10: false
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 1 negated 10: true
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 1 value 10: null
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 1 has 11: false
1 get 11: "default"
1 void 11: true
<Undefined array key 1> 1 plain 11: null
<Undefined array key 1> <Undefined array key 1> 1 branch 11: "no"
1 either 11: false
1 negated 11: true
1 value 11: null
1 has 12: true
1 get 12: {"a":"x"}
1 void 12: false
1 plain 12: {"a":"x"}
1 branch 12: "yes"
1 either 12: true
1 negated 12: false
1 value 12: {"a":"x"}
1 has 13: TypeError: Cannot access offset of type Key in isset or empty
1 get 13: TypeError: Cannot access offset of type Key on array
1 void 13: TypeError: Cannot access offset of type Key in isset or empty
1 plain 13: TypeError: Cannot access offset of type Key on array
1 branch 13: TypeError: Cannot access offset of type Key in isset or empty
1 either 13: TypeError: Cannot access offset of type Key in isset or empty
1 negated 13: TypeError: Cannot access offset of type Key in isset or empty
1 value 13: TypeError: Cannot access offset of type Key on array
1 has 14: TypeError: Cannot access offset of type array in isset or empty
1 get 14: TypeError: Cannot access offset of type array on array
1 void 14: TypeError: Cannot access offset of type array in isset or empty
1 plain 14: TypeError: Cannot access offset of type array on array
1 branch 14: TypeError: Cannot access offset of type array in isset or empty
1 either 14: TypeError: Cannot access offset of type array in isset or empty
1 negated 14: TypeError: Cannot access offset of type array in isset or empty
1 value 14: TypeError: Cannot access offset of type array on array
<Resource ID#3 used as offset, casting to integer (3)> 1 has 15: false
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 1 get 15: "default"
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 1 void 15: true
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> 1 plain 15: null
<Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> <Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> <Resource ID#3 used as offset, casting to integer (3)> 1 branch 15: "no"
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 1 either 15: false
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 1 negated 15: true
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 1 value 15: null
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 1 has2 0: true
1 get2 0: "x"
1 plain2 0: "x"
1 get3 0: "default"
1 has2 1: false
1 get2 1: "default"
<Undefined array key "n"> 1 plain2 1: null
<Undefined array key "n"> <Undefined array key "n"> 1 get3 1: "default"
1 has2 2: false
1 get2 2: "default"
<Undefined array key "s"> 1 plain2 2: null
<Undefined array key "s"> <Undefined array key "s"> 1 get3 2: "default"
1 has2 3: false
1 get2 3: "default"
1 plain2 3: TypeError: Cannot access offset of type string on string
1 get3 3: "default"
1 has2 4: false
1 get2 4: "default"
<Undefined array key "n"> <Trying to access array offset on null> 1 plain2 4: null
<Undefined array key "n"> <Trying to access array offset on null> <Undefined array key "n"> <Trying to access array offset on null> 1 get3 4: "default"
1 has2 5: false
1 get2 5: "default"
<Undefined array key "missing"> <Trying to access array offset on null> 1 plain2 5: null
<Undefined array key "missing"> <Trying to access array offset on null> <Undefined array key "missing"> <Trying to access array offset on null> 1 get3 5: "default"
1 has2 6: false
1 get2 6: "default"
<Undefined array key "missing"> <Trying to access array offset on null> 1 plain2 6: null
<Undefined array key "missing"> <Trying to access array offset on null> <Undefined array key "missing"> <Trying to access array offset on null> 1 get3 6: "default"
1 has2 7: false
1 get2 7: "default"
<Undefined array key "n"> <Trying to access array offset on null> 1 plain2 7: null
<Undefined array key "n"> <Trying to access array offset on null> <Undefined array key "n"> <Trying to access array offset on null> 1 get3 7: "default"
<Implicit conversion from float 5.5 to int loses precision> 1 has2 8: false
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> 1 get2 8: "default"
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> 1 plain2 8: null
<Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.5 to int loses precision> 1 get3 8: "default"
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 1 lost deep: [false,"default",false]
<Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 1 lost missing: [false,"default",false]
<Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 1 lost n: [false,"default",false]
<Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 1 private: ["base-hidden","base-hidden","base-hidden"]
1 uninit: [false,"default","default"]
1 uninitPlain: Error: Typed property Base::$unset must not be accessed before initialization
1 scalars 0: [true,"w",false,false]
1 scalars 9: [false,"default",false,false]
1 scalars 1: [true,"o",false,false]
1 scalars x: [false,"default",false,false]
1 scalars -1: [true,"d",false,false]
1 outside: [false,false,false,"default"]
2 has 0: true
2 get 0: "child"
2 void 0: false
2 plain 0: "child"
2 branch 0: "yes"
2 either 0: true
2 negated 0: false
2 value 0: "child"
2 has 1: false
2 get 1: "default"
2 void 1: true
<Undefined array key "n"> 2 plain 1: null
<Undefined array key "n"> <Undefined array key "n"> 2 branch 1: "no"
2 either 1: false
2 negated 1: true
2 value 1: null
2 has 2: false
2 get 2: "default"
2 void 2: true
<Undefined array key "f"> 2 plain 2: null
<Undefined array key "f"> <Undefined array key "f"> 2 branch 2: "no"
2 either 2: false
2 negated 2: true
2 value 2: null
2 has 3: false
2 get 3: "default"
2 void 3: true
<Undefined array key "z"> 2 plain 3: null
<Undefined array key "z"> <Undefined array key "z"> 2 branch 3: "no"
2 either 3: false
2 negated 3: true
2 value 3: null
2 has 4: false
2 get 4: "default"
2 void 4: true
<Undefined array key 5> 2 plain 4: null
<Undefined array key 5> <Undefined array key 5> 2 branch 4: "no"
2 either 4: false
2 negated 4: true
2 value 4: null
2 has 5: false
2 get 5: "default"
2 void 5: true
<Undefined array key 5> 2 plain 5: null
<Undefined array key 5> <Undefined array key 5> 2 branch 5: "no"
2 either 5: false
2 negated 5: true
2 value 5: null
2 has 6: false
2 get 6: "default"
2 void 6: true
<Undefined array key ""> 2 plain 6: null
<Undefined array key ""> <Undefined array key ""> 2 branch 6: "no"
2 either 6: false
2 negated 6: true
2 value 6: null
<Using null as an array offset is deprecated, use an empty string instead> 2 has 7: false
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 2 get 7: "default"
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 2 void 7: true
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> 2 plain 7: null
<Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> <Using null as an array offset is deprecated, use an empty string instead> <Undefined array key ""> <Using null as an array offset is deprecated, use an empty string instead> 2 branch 7: "no"
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 2 either 7: false
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 2 negated 7: true
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 2 value 7: null
<Using null as an array offset is deprecated, use an empty string instead> <Using null as an array offset is deprecated, use an empty string instead> 2 has 8: false
2 get 8: "default"
2 void 8: true
<Undefined array key "missing"> 2 plain 8: null
<Undefined array key "missing"> <Undefined array key "missing"> 2 branch 8: "no"
2 either 8: false
2 negated 8: true
2 value 8: null
2 has 9: false
2 get 9: "default"
2 void 9: true
<Undefined array key 1> 2 plain 9: null
<Undefined array key 1> <Undefined array key 1> 2 branch 9: "no"
2 either 9: false
2 negated 9: true
2 value 9: null
<Implicit conversion from float 5.7 to int loses precision> 2 has 10: false
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 2 get 10: "default"
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 2 void 10: true
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Undefined array key 5> 2 plain 10: null
<Implicit conversion from float 5.7 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.7 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.7 to int loses precision> 2 branch 10: "no"
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 2 either 10: false
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 2 negated 10: true
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 2 value 10: null
<Implicit conversion from float 5.7 to int loses precision> <Implicit conversion from float 5.7 to int loses precision> 2 has 11: false
2 get 11: "default"
2 void 11: true
<Undefined array key 1> 2 plain 11: null
<Undefined array key 1> <Undefined array key 1> 2 branch 11: "no"
2 either 11: false
2 negated 11: true
2 value 11: null
2 has 12: true
2 get 12: {"a":"x"}
2 void 12: false
2 plain 12: {"a":"x"}
2 branch 12: "yes"
2 either 12: true
2 negated 12: false
2 value 12: {"a":"x"}
2 has 13: TypeError: Cannot access offset of type Key in isset or empty
2 get 13: TypeError: Cannot access offset of type Key on array
2 void 13: TypeError: Cannot access offset of type Key in isset or empty
2 plain 13: TypeError: Cannot access offset of type Key on array
2 branch 13: TypeError: Cannot access offset of type Key in isset or empty
2 either 13: TypeError: Cannot access offset of type Key in isset or empty
2 negated 13: TypeError: Cannot access offset of type Key in isset or empty
2 value 13: TypeError: Cannot access offset of type Key on array
2 has 14: TypeError: Cannot access offset of type array in isset or empty
2 get 14: TypeError: Cannot access offset of type array on array
2 void 14: TypeError: Cannot access offset of type array in isset or empty
2 plain 14: TypeError: Cannot access offset of type array on array
2 branch 14: TypeError: Cannot access offset of type array in isset or empty
2 either 14: TypeError: Cannot access offset of type array in isset or empty
2 negated 14: TypeError: Cannot access offset of type array in isset or empty
2 value 14: TypeError: Cannot access offset of type array on array
<Resource ID#3 used as offset, casting to integer (3)> 2 has 15: false
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 2 get 15: "default"
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 2 void 15: true
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> 2 plain 15: null
<Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> <Resource ID#3 used as offset, casting to integer (3)> <Undefined array key 3> <Resource ID#3 used as offset, casting to integer (3)> 2 branch 15: "no"
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 2 either 15: false
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 2 negated 15: true
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 2 value 15: null
<Resource ID#3 used as offset, casting to integer (3)> <Resource ID#3 used as offset, casting to integer (3)> 2 has2 0: true
2 get2 0: "x"
2 plain2 0: "x"
2 get3 0: "default"
2 has2 1: false
2 get2 1: "default"
<Undefined array key "n"> 2 plain2 1: null
<Undefined array key "n"> <Undefined array key "n"> 2 get3 1: "default"
2 has2 2: false
2 get2 2: "default"
<Undefined array key "s"> 2 plain2 2: null
<Undefined array key "s"> <Undefined array key "s"> 2 get3 2: "default"
2 has2 3: false
2 get2 3: "default"
2 plain2 3: TypeError: Cannot access offset of type string on string
2 get3 3: "default"
2 has2 4: false
2 get2 4: "default"
<Undefined array key "n"> <Trying to access array offset on null> 2 plain2 4: null
<Undefined array key "n"> <Trying to access array offset on null> <Undefined array key "n"> <Trying to access array offset on null> 2 get3 4: "default"
2 has2 5: false
2 get2 5: "default"
<Undefined array key "missing"> <Trying to access array offset on null> 2 plain2 5: null
<Undefined array key "missing"> <Trying to access array offset on null> <Undefined array key "missing"> <Trying to access array offset on null> 2 get3 5: "default"
2 has2 6: false
2 get2 6: "default"
<Undefined array key "missing"> <Trying to access array offset on null> 2 plain2 6: null
<Undefined array key "missing"> <Trying to access array offset on null> <Undefined array key "missing"> <Trying to access array offset on null> 2 get3 6: "default"
2 has2 7: false
2 get2 7: "default"
<Undefined array key "n"> <Trying to access array offset on null> 2 plain2 7: null
<Undefined array key "n"> <Trying to access array offset on null> <Undefined array key "n"> <Trying to access array offset on null> 2 get3 7: "default"
<Implicit conversion from float 5.5 to int loses precision> 2 has2 8: false
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> 2 get2 8: "default"
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> 2 plain2 8: null
<Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.5 to int loses precision> <Undefined array key 5> <Implicit conversion from float 5.5 to int loses precision> 2 get3 8: "default"
<Implicit conversion from float 5.5 to int loses precision> <Implicit conversion from float 5.5 to int loses precision> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 2 lost deep: [false,"default",false]
<Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 2 lost missing: [false,"default",false]
<Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 2 lost n: [false,"default",false]
<Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> <Undefined variable $undefined> <Undefined variable $undefined> <Undefined variable $undefined> <Using null as an array offset is deprecated, use an empty string instead> 2 private: ["base-hidden","base-hidden","base-hidden"]
2 uninit: [false,"default","default"]
2 uninitPlain: Error: Typed property Base::$unset must not be accessed before initialization
2 scalars 0: [true,"w",false,false]
2 scalars 9: [false,"default",false,false]
2 scalars 1: [true,"o",false,false]
2 scalars x: [false,"default",false,false]
2 scalars -1: [true,"d",false,false]
2 outside: [false,false,false,"default"]
child private: "child-hidden"
static: ["static","child-static","none"]
any array a: [true,{"b":1},false]
any2 array a: [false,"default"]
any array no: [false,"default",true]
any2 array no: [false,"default"]
any array null: [false,"default",true]
any2 array null: [false,"default"]
any array 0: [false,"default",true]
any2 array 0: [false,"default"]
[exists "a"][exists "a"][get "a"][exists "a"][get "a"]any bag a: [true,{"a":"bag-a"},false]
[exists "a"][exists "a"][get "a"][exists "a"][get "a"][exists "a"][exists "a"][get "a"][exists "a"][get "a"][exists "a"][get "a"][exists "a"][get "a"]any2 bag a: [true,"bag-a"]
[exists "a"][get "a"][exists "a"][get "a"][exists "a"][get "a"][exists "a"][get "a"][exists "no"][exists "no"][exists "no"]any bag no: [false,"default",true]
[exists "no"][exists "no"][exists "no"][exists "no"][exists "no"][exists "no"][exists "no"][exists "no"]any2 bag no: [false,"default"]
[exists "no"][exists "no"][exists "no"][exists "no"][exists "null"][exists "null"][get "null"][exists "null"][get "null"]any bag null: [true,"default",true]
[exists "null"][exists "null"][get "null"][exists "null"][get "null"][exists "null"][exists "null"][get "null"][exists "null"][get "null"][exists "null"][get "null"][exists "null"][get "null"]any2 bag null: [false,"default"]
[exists "null"][get "null"][exists "null"][get "null"][exists "null"][get "null"][exists "null"][get "null"][exists 0][exists 0][get 0][exists 0][get 0]any bag 0: [true,{"a":"bag-0"},false]
[exists 0][exists 0][get 0][exists 0][get 0][exists 0][exists 0][get 0][exists 0][get 0][exists 0][get 0][exists 0][get 0]any2 bag 0: [true,"bag-0"]
[exists 0][get 0][exists 0][get 0][exists 0][get 0][exists 0][get 0]any object a: [true,{"b":2},false]
any2 object a: [false,"default"]
any object no: [false,"default",true]
any2 object no: [false,"default"]
any object null: [false,"default",true]
any2 object null: [false,"default"]
any object 0: [false,"default",true]
any2 object 0: [false,"default"]
any null a: [false,"default",true]
any2 null a: [false,"default"]
any null no: [false,"default",true]
any2 null no: [false,"default"]
any null null: [false,"default",true]
any2 null null: [false,"default"]
any null 0: [false,"default",true]
any2 null 0: [false,"default"]
any text a: [false,"default",true]
any2 text a: [false,"default"]
any text no: [false,"default",true]
any2 text no: [false,"default"]
any text null: [false,"default",true]
any2 text null: [false,"default"]
any text 0: [true,"a",false]
any2 text 0: [false,"default"]
any false a: [false,"default",true]
any2 false a: [false,"default"]
any false no: [false,"default",true]
any2 false no: [false,"default"]
any false null: [false,"default",true]
any2 false null: [false,"default"]
any false 0: [false,"default",true]
any2 false 0: [false,"default"]
bound: [true,false,"by-ref","by-ref",true]
bound empty: [false,"default"]
element ref: [true,{"x":"inner"},"inner",false]
element ref null: [false,"default",false]
unset typed: [false,"default"]
unset plain: Error: Typed property Base::$items must not be accessed before initialization
magic own: [true,"secret"]
[isset items][get items][isset any][get any][isset secret][get secret][isset secret][get secret]magic outside: [true,true,true,1]
[isset items][get items][isset any][get any][isset secret][get secret][isset secret][get secret][isset items][get items][isset any][get any][isset secret][get secret][isset secret][get secret][isset secret][get secret][isset secret][get secret]magic unset: [true,1]
[isset secret][get secret][isset secret][get secret][isset secret][get secret][isset secret][get secret][isset secret][get secret][isset secret][get secret]magic unset n: [false,"default"]
[isset secret][get secret][isset secret][get secret][isset secret][get secret][isset secret][get secret][hook][hook][virtual]hooks: [true,1,true]
[hook][hook][virtual][hook][hook][virtual][hook][hook][virtual]hooks h: [true,"hooked",false]
[hook][hook][virtual][hook][hook][virtual]dynamic none: [false,"default"]
dynamic: [true,1]
dynamic gone: [false,"default"]
[init]lazy: [true,1]
[proxy]proxy: [true,"child"]
closure Base Base: [true,1,true]
closure Base Child: [true,1,false]
closure Child Base: [true,"child",true]
closure Child Child: [true,"child",true]
closure unscoped: [false,"default",false]
read set ~kept gone ~next 
