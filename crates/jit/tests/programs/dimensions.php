<?php
declare(strict_types=1);

class Bag {
    public static string $tag = 'base';
    private array $c = ['null'=>false];
    public function __construct(public array $a, public array $b, public string $name) {}
    public function has($key) { return isset($this->a[$key]); }
    public function inside($group, $key) { return isset($this->a[$group][$key]); }
    public function either($key) { return isset($this->a[$key]) || isset($this->b[$key]); }
    public function any($key) { return isset($this->a[$key]) || isset($this->b[$key]) || isset($this->c[$key]); }
    public function deep($a, $b, $c, $default = null) { return $this->a[$a][$b][$c] ?? $default; }
    public function read($key) { return $this->a[$key]; }
    public function pick($key, $default = null) { return $this->a[$key] ?? $default; }
    public function nested($key, $sub, $default = null) { return $this->a[$key][$sub] ?? $default; }
    public static function tag() { return static::$tag; }
    public function name(): string { return $this->name; }
    public function longLabel(string $p): string { return $p . ":" . $p . $this->name(); }
    public function label(string $p = "bag"): string { return $p . ":" . $this->name(); }
}
class ChildBag extends Bag {
    public static string $tag = 'child';
    public function name(): string { echo "override\n"; return "child"; }
}
function literalNumber() { return 42; }
function literalFlag() { return false; }
function literalNull() { return null; }
var_dump(literalNumber(), literalFlag(), literalNull());
function prefix($x) { return "p\0" . $x; }
function pair($x, $y) { return $x . $y; }
function pathOf($a, $b, $c, $d) { return $a . '/' . $b . '/' . $c . '/' . $d; }
function first($x) { return $x[0] ?? "missing"; }
function exercise(Bag $bag, int $i) {
    $key = ['7', '07', 'no', 'null', 'false'][$i % 5];
    return [$bag->has(key: $key), $bag->inside('nested', $key), $bag->either($key), $bag->any($key), $bag->deep('tree', 'k', $key, 'no'), $bag->read('07'), $bag->pick($key),
        $bag->pick($key, ['other']), $bag->nested('nested', $key, 'absent'),
        $bag->nested('nested', '7'), $bag::tag(), $bag->label(),
        $bag->label("A\0"), $bag->longLabel("L"), prefix("x\0"), pair("0", ''), pathOf("api", "a", "", "x"), first($i % 2 ? [] : ['ok'])];
}
$bag = new Bag([7=>[1], '07'=>'zero', 'null'=>null, 'false'=>false, 'nested'=>[7=>'deep'], 'tree'=>['k'=>[7=>'yes']]], ['no'=>true], "a\0b");
for ($i=0; $i<320; ++$i) {
    $row = exercise($bag, $i);
    if ($i>=315) echo json_encode($row), "\n";
}
$value = $bag->pick('7'); $value[] = 2;
var_dump($bag->read('7'), $value);
$ref = 'a';
$bag->a['ref'] =& $ref;
echo $bag->pick('ref'), "\n";
$ref = null;
var_dump($bag->has(key: 'ref'), $bag->pick('ref', true));
$alias =& $bag->a;
$alias['ref'] = 42;
var_dump($bag->has(key: 'ref'), $bag->read('ref'), $ref);
$child = new ChildBag([], [], 'parent');
echo $child->longLabel("L"), $child->label(), ' ', $child::tag(), ' ', $bag::tag(), "\n";
Bag::$tag = 'changed';
echo $bag::tag(), "\n";
set_error_handler(function ($level, $message) {
    echo "$level $message ", prefix('handler'), "\n";
    return true;
});
var_dump($bag->read('bad'), $bag->read(7.5), pair([], 'x'));
restore_error_handler();
class Convert {
    function __toString() { echo "convert ", prefix('nested'), "\n"; return 'str'; }
    function __destruct() { echo "drop\n"; }
}
echo pair(new Convert, '!'), "\n";
try { $bag->pick([]); } catch (Throwable $e) {
    echo get_class($e),' ',$e->getMessage(),' ',$e->getTrace()[0]['function'],"\n";
}
class Hook {
    public array $a { get { echo "hook\n"; return ['x'=>1]; } }
    function get($key) { return $this->a[$key] ?? 2; }
}
$hook = new Hook;
for ($i=0; $i<40; ++$i) echo $hook->get('x'), "\n";
class Magic {
    function __isset($name) { echo "isset ", $name, "\n"; return true; }
    function __get($name) { echo "get ", $name, "\n"; return ['x' => 3]; }
    function value($k) { return $this->missing[$k] ?? 'none'; }
}
$magic = new Magic;
for ($i=0; $i<20; ++$i) echo $magic->value('x'), "\n";
class Drop {
    function __construct(public $id) {}
    function __destruct() { echo 'drop ', $this->id, "\n"; }
}
$bag = new Bag([], [], 'objects');
$bag->a['object'] = new Drop('selected');
$kept = $bag->pick('object', new Drop('fallback'));
unset($bag->a['object']);
echo "kept ", $kept->id, "\n";
unset($kept);
