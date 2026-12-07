--TEST--
Leaf call consumers preserve late binding, argument errors and property values
--FILE--
<?php
class Bucket {
    protected static $slot;
    public static function value() {
        return static::$slot ??= static::initialize();
    }
    protected static function initialize() {
        echo debug_backtrace(DEBUG_BACKTRACE_IGNORE_ARGS, 2)[1]['function'], "\n";
        return static::class;
    }
    static function bind(&$v) { static::$slot =& $v; }
    public function __construct(private $item) {}
    function item() { return $this->item; }
    function present($key) { return isset($this->item[$key]); }
    static function convert(string|self $v): string {
        return $v instanceof self ? $v->item() : $v;
    }
}
class ChildBucket extends Bucket { protected static $slot; }
class DerivedDate extends DateTimeImmutable {
    function render(string $format): string { return parent::format($format); }
}
function accept($v) { return $v; }
function outer($b) { return $b->item(); }
function calls($b) {
    if ($b->item()) echo 'yes ';
    echo outer($b), ' ', accept($b->item()), "\n";
}
foreach ([Bucket::class, ChildBucket::class, Bucket::class] as $c) echo $c::value(), "\n";
$alias = false;
ChildBucket::bind($alias);
echo (int) ChildBucket::value(), "\n";
$alias = null;
echo ChildBucket::value(), ' ', $alias, "\n";
$d = new DerivedDate('2001-02-03 UTC');
function render($d, $format) { return $d->render($format); }
for ($i = 0; $i < 3; ++$i) {
    calls(new Bucket($i));
    echo render($d, 'Y-m-d'), ' ', $d->render(strtolower('D')), "\n";
}
echo Bucket::convert('abc'), ' ', Bucket::convert(new Bucket('xyz')), "\n";
foreach (['0', '00', 'missing', 'null'] as $key) {
    $b = new Bucket([0 => false, '00' => [], 'null' => null]);
    echo (int)$b->present($key);
}
echo "\n";
try { render($d, []); } catch (TypeError $e) { echo $e->getTrace()[0]['function'], "\n"; }
function id1($value) { return $value; }
function pair_sum(int $a, int $b): int { return $a + $b; }
function truth() { return true; }
function &alias(&$value) { return $value; }
function fallback($a = null) { return func_get_args(); }
$a = ['k' => 1];
$b = id1($a); $b['k'] = 7;
$r =& alias($a['k']); $r++;
echo $a['k'], ' ', $b['k'], ' ', pair_sum(1, 2), ' ', truth(), ' ', count(fallback()), "\n";
class Dictionary {
    public array $map;
    public function has($k) { return isset($this->map[$k]); }
}
class HookDictionary extends Dictionary {
    public array $map { get { echo "hook "; return ['k' => 4]; } }
}
class MagicDictionary extends Dictionary {
    public function __isset($name) { echo "isset "; return true; }
    public function __get($name) { echo "get "; return ['k' => 1]; }
}
function in_dict($d) {
    switch (true) {
        case isset($d->map['missing']): echo 'missing '; break;
        case isset($d->map['k']): echo 'k '; break;
        default: echo 'empty ';
    }
    echo (int)$d->has('k'), "\n";
}
$d = new Dictionary;
$d->map = ['k' => &$a['k']];
in_dict($d); in_dict($d);
$r = null;
in_dict($d);
$m = new MagicDictionary; unset($m->map);
in_dict($m);
in_dict(new HookDictionary);
$lazy = (new ReflectionClass(Dictionary::class))->newLazyGhost(function ($obj) {
    echo 'lazy ';
    $obj->map = ['k' => false];
});
in_dict($lazy);
function missingOrEmpty($values) {
    switch (false) {
        case isset($values[0], $values[1]): return 'missing';
        case empty($values[0]): return 'set';
        default: return 'zero';
    }
}
foreach ([[], [false, true], [2, true]] as $v) echo missingOrEmpty($v), "\n";
class Pipe extends Bucket {
    public function take($value) { return json_encode(func_get_args()); }
    public function forward() { return $this->take($this->item()); }
}
foreach ([1, 2, 3] as $i) echo (new Pipe([$i]))->forward(), "\n";
--EXPECT--
value
Bucket
value
ChildBucket
Bucket
0
value
ChildBucket ChildBucket
0 0
2001-02-03 03
yes 1 1
2001-02-03 03
yes 2 2
2001-02-03 03
abc xyz
1100
render
2 7 3 1 0
k 1
k 1
empty 0
isset get isset get k isset get 1
hook hook k hook 1
lazy k 1
missing
zero
set
[[1]]
[[2]]
[[3]]
