--TEST--
Reads of a property named at run time call __get and __isset with PHP's guards, scopes and fallbacks
--FILE--
<?php
// Dynamic-name __get / __isset parity
class A {
    public $pub = 'pub';
    protected $prot = 'prot';
    private $priv = 'priv';
    public static $st = 'static';
    public int $typed;
    public $log = [];
    public function __get(string $name): mixed {
        $this->log[] = "get:" . (preg_match('/^[ -~]*$/', $name) ? $name : bin2hex($name));
        if ($name === 'recurse') { return $this->$name ?? 'fallback'; }
        if ($name === 'again') { $k = 'again'; return $this->$k; }
        if ($name === 'boom') { throw new RuntimeException("boom $name"); }
        if ($name === 'nested') { $k = 'other'; return 'n(' . $this->$k . ')'; }
        return "magic:$name";
    }
    public function __isset($name) { $this->log[] = "isset:$name"; return $name !== 'missing'; }
    public function read($k) { return $this->$k; }
    public function iss($k) { return isset($this->$k); }
    public function emp($k) { return empty($this->$k); }
    public function coal($k) { return $this->$k ?? 'dflt'; }
}
$a = new A;
foreach (['pub', 'prot', 'priv', 'foo', 'recurse', 'nested', '123', 'missing'] as $k) {
    echo $k, ' outside=', var_export($a->$k, true), ' inside=', var_export($a->read($k), true), "\n";
}
foreach (['pub', 'prot', 'foo', 'missing', 'priv'] as $k) {
    echo $k, ' isset=', var_export(isset($a->$k), true), '/', var_export($a->iss($k), true),
        ' empty=', var_export(empty($a->$k), true), '/', var_export($a->emp($k), true),
        ' coal=', var_export($a->$k ?? 'd', true), '/', var_export($a->coal($k), true), "\n";
}
try { $k = 'boom'; echo $a->$k; } catch (RuntimeException $e) { echo "caught ", $e->getMessage(), "\n"; }
try { $k = 'boom'; echo $a->read($k); } catch (RuntimeException $e) { echo "caught ", $e->getMessage(), "\n"; }
// after exception, the guard must be gone: __get called again
$k = 'boom2'; echo $a->$k, "\n";
// recursion on the same name: second read sees no __get -> warning + null
$k = 'again'; var_dump($a->$k);
var_dump($a->read('again'));
// dynamic property of that name is read instead of __get
$a->{'dynp'} = 'dyn';
echo $a->read('dynp'), "\n";
// static property: notice
$k = 'st';
echo var_export(@$a->$k, true), "\n";
// typed uninitialized declared property
try { var_dump($a->read('typed')); } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
// unset declared property -> __get
unset($a->pub);
echo $a->read('pub'), "\n";
// int name
echo $a->read(5), "\n";
// non-utf8 name
echo bin2hex($a->read("\xff\xfe")), "\n";
// empty name
try { echo var_export($a->read(''), true), "\n"; } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { echo bin2hex($a->read("\0x")), "\n"; } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
echo implode(',', $a->log), "\n";

// chains: $this->resource->{$key}
class R { public $resource; function __construct($r) { $this->resource = $r; }
  public function __get($key) { return $this->resource->{$key}; }
  public function __isset($key) { return isset($this->resource->{$key}); } }
class M { public $attributes = ['x' => 1, 'y' => null];
  public function __get($key) { return $this->attributes[$key] ?? "none:$key"; }
  public function __isset($key) { return isset($this->attributes[$key]); } }
$r = new R(new M);
echo $r->x, ' ', var_export($r->y, true), ' ', $r->z, ' ', var_export(isset($r->x), true), var_export(isset($r->y), true), var_export(isset($r->z), true), "\n";
echo var_export($r->attributes, true), "\n";
// __get without __isset, dynamic name via isset/empty/??
class N { public function __get($n) { return $n === 'zero' ? 0 : "v$n"; } public function t($k) { return [isset($this->$k), empty($this->$k), $this->$k ?? 'd']; } }
var_dump((new N)->t('zero'), (new N)->t('a'));
// returns by reference __get (not plain): must still work
class Ref { private $data = ['a' => 1]; public function &__get($n) { return $this->data[$n]; } public function t($k) { $x = &$this->$k; $x = 99; return $this->data; } }
var_dump((new Ref)->t('a'));
// private scope: subclass reading parent's private via dynamic name -> __get
class P { private $secret = 's'; public function __get($n) { return "P::__get($n)"; } }
class Q extends P { public function r($k) { return $this->$k; } }
echo (new Q)->r('secret'), "\n";
// closure scope
$c = function ($k) { return $this->$k; };
echo Closure::bind($c, new A, A::class)('priv'), ' ', Closure::bind($c, new A, null)('priv'), "\n";
// deep recursion limit sanity
class Deep { public function __get($n) { $m = $n . 'x'; return strlen($n) > 50 ? $n : $this->$m; } }
echo strlen((new Deep)->{'a'}), "\n";
// backtrace through a dynamic-name read
class B { function __get($name) { debug_print_backtrace(); return 1; } function r($k) { return $this->$k; } }
(new B)->r('missing');
--EXPECTF--
pub outside='pub' inside='pub'
prot outside='magic:prot' inside='prot'
priv outside='magic:priv' inside='priv'
foo outside='magic:foo' inside='magic:foo'
recurse outside='fallback' inside='fallback'
nested outside='n(magic:other)' inside='n(magic:other)'
123 outside='magic:123' inside='magic:123'
missing outside='magic:missing' inside='magic:missing'
pub isset=true/true empty=false/false coal='pub'/'pub'
prot isset=true/true empty=false/false coal='magic:prot'/'prot'
foo isset=true/true empty=false/false coal='magic:foo'/'magic:foo'
missing isset=false/false empty=true/true coal='d'/'dflt'
priv isset=true/true empty=false/false coal='magic:priv'/'priv'
caught boom boom
caught boom boom
magic:boom2

Warning: Undefined property: A::$again in %s on line 13
NULL

Warning: Undefined property: A::$again in %s on line 13
NULL

Deprecated: Creation of dynamic property A::$dynp is deprecated in %s on line 41
dyn
'magic:st'
Error: Typed property A::$typed must not be accessed before initialization
magic:pub
magic:5
6d616769633afffe
'magic:'
6d616769633a0078
get:prot,get:priv,get:foo,get:foo,get:recurse,isset:recurse,get:recurse,isset:recurse,get:nested,get:other,get:nested,get:other,get:123,get:123,get:missing,get:missing,isset:prot,isset:prot,get:prot,isset:prot,get:prot,isset:foo,isset:foo,isset:foo,get:foo,isset:foo,get:foo,isset:foo,get:foo,isset:foo,get:foo,isset:missing,isset:missing,isset:missing,isset:missing,isset:missing,isset:missing,isset:priv,isset:priv,get:priv,isset:priv,get:priv,get:boom,get:boom,get:boom2,get:again,get:again,get:st,get:pub,get:5,get:fffe,get:,get:0078
1 'none:y' none:z truefalsefalse
array (
  'x' => 1,
  'y' => NULL,
)
array(3) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
  [2]=>
  int(0)
}
array(3) {
  [0]=>
  bool(false)
  [1]=>
  bool(true)
  [2]=>
  string(2) "va"
}
array(1) {
  ["a"]=>
  int(99)
}
P::__get(secret)
priv magic:priv
51
#0 %s(87): B->__get('missing')
#1 %s(88): B->r('missing')
