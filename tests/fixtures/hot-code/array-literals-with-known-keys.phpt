--TEST--
Array literals with known keys: order, duplicates, warnings, destructors, references, constant expressions
--FILE--
<?php
// Array literals whose keys are all known start from one that has them.
set_error_handler(function (int $no, string $text, string $file, int $line) {
    echo "  [$text on line $line]\n";
    return true;
});
class Loud
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "  ~$this->name\n"; }
}
function say(string $text, mixed $value = null) { echo "  <$text>\n"; return $value; }

function record(int $id, string $name, array $tags)
{
    return ['id' => $id, 'name' => trim($name), 'type' => 'text', 'tags' => $tags, 'on' => true, 'n' => null];
}
echo "values\n";
$a = record(1, ' a ', ['x']);
$b = record(2, 'b', []);
var_dump($a, $b === record(2, 'b', []), $a == $b);
$a['id'] = 9; $a['more'] = 1; $a[] = 'next';
var_dump(array_keys($a), record(1, 'a', [])['id']);

echo "order\n";
$r = ['b' => say('b', 1), 'k' => 5, 'a' => say('a', 2), 'c' => ['d' => say('d', 3), 'e' => 4]];
echo json_encode($r), "\n";

echo "numbers\n";
$x = 'v';
var_dump([5 => $x, $x, 'k' => $x, $x, 2 => 1, 0], [-3 => $x, $x], ['7' => $x, $x], [1.5 => $x], [true => $x, $x], [null => $x]);
$m = [3 => $x, 'z' => 1]; $m[] = 'w'; echo json_encode($m), "\n";
$list = [0 => $x, 1 => $x]; $list[] = 1; var_dump(array_is_list($list)); echo json_encode($list), "\n";
$full = [PHP_INT_MAX => $x]; try { $full[] = 1; } catch (Error $e) { echo $e->getMessage(), "\n"; }
try { $full = [PHP_INT_MAX => $x, $x]; } catch (Error $e) { echo $e->getMessage(), "\n"; }

echo "twice\n";
var_dump(['a' => $x, 'b' => 1, 'a' => 2], ['a' => 1, 'a' => $x], [1 => $x, '1' => 'last'], ['a' => say('first', 1), 'a' => say('second', 2)]);
$loud = ['a' => new Loud('replaced'), 'b' => say('b'), 'a' => 1, 'c' => say('c')];

echo "undefined\n";
function missing()
{
    return [
        'a' => $nothing,
        'b' => 1,
        'c' =>
            $nowhere,
        'd' => say('d', 4),
    ];
}
var_dump(missing());
function missingKey() { return ['a' => $none, $key => $value, 'c' => 1]; }
try { var_dump(missingKey()); } catch (Error $e) { echo $e->getMessage(), "\n"; }

echo "a handler that throws\n";
function throws()
{
    set_error_handler(function (int $no, string $text) { throw new Exception($text); });
    try {
        return ['x' => new Loud('in an array that never was'), 'y' => $gone, 'z' => say('never')];
    } catch (Exception $e) {
        echo "  caught ", $e->getMessage(), "\n";
    } finally {
        restore_error_handler();
    }
    return null;
}
throws();

echo "references\n";
function references(array &$byReference)
{
    $value = 1;
    $alias = &$value;
    $array = ['v' => $value, 'r' => &$value, 'w' => $byReference];
    $value = 2;
    $byReference[] = 'later';
    return $array;
}
$outer = ['o'];
$result = references($outer);
echo json_encode([$result, $outer]), "\n";
$plain = 1; $same = &$plain;
$copy = ['v' => $plain, 'k' => 0]; $plain = 5; echo json_encode($copy), "\n";

echo "who holds what\n";
function hold()
{
    $object = new Loud('held');
    $holder = ['object' => $object, 'n' => 1];
    unset($object);
    echo "  still there\n";
    $holder['object'] = null;
    echo "  gone\n";
    $two = ['object' => new Loud('temporary'), 'n' => 1];
    $two = ['object' => new Loud('second'), 'n' => 2];
    echo "  end\n";
}
hold();
say('argument', ['o' => new Loud('argument')]);
echo "  after\n";
['a' => new Loud('statement'), 'b' => 1];
echo "  after\n";
echo count(['a' => new Loud('counted'), 'b' => 1]), "\n";
if (['a' => new Loud('condition'), 'b' => 1]) { echo "  in\n"; }

echo "the same place again\n";
$all = [];
for ($i = 0; $i < 3; $i++) {
    $row = ['i' => $i, 'inner' => ['j' => $i * 2, 'k' => 'fixed'], 'list' => [$i, 'x' => $i]];
    $row['inner']['k'] .= $i;
    $all[] = $row;
    $row['i'] = 'changed';
}
echo json_encode($all), "\n";
$self = []; for ($i = 0; $i < 3; $i++) { $self = ['before' => $self, 'i' => $i]; }
echo json_encode($self), "\n";

echo "large\n";
$v = 1;
$large = ['a' => $v, 'b' => 2, 'c' => $v, 'd' => 4, 'e' => $v, 'f' => 6, 'g' => $v, 'h' => 8, 'i' => $v, 'j' => 10, 'k' => $v, 'l' => 12];
$other = ['a' => $v, 'b' => 2, 'c' => $v, 'd' => 4, 'e' => $v, 'f' => 6, 'g' => $v, 'h' => 8, 'i' => $v, 'j' => 10, 'k' => $v, 'l' => 12];
unset($large['b'], $large['k']); $large['m'] = 13; $large['b'] = 'again';
echo json_encode([$large, isset($large['k']), $large['l'], $other['b'], $other['k'], isset($other['m'])]), "\n";
foreach ($other as $key => &$each) { if ($key === 'c') { $other['late'] = 1; } $each = "$key$each"; } unset($each);
echo json_encode($other), "\n";

echo "generators and exceptions\n";
function parts() { $got = ['first' => yield 1, 'k' => 0, 'second' => yield 2, 'o' => new Loud('generated')]; echo json_encode($got), "\n"; return $got['second']; }
$g = parts(); $g->current(); $g->send('A'); $g->send('B'); echo $g->getReturn(), "\n";
$g = parts(); $g->current(); $g->send('A'); unset($g); echo "  left\n";
function fails() { throw new Exception('no'); }
try { $never = ['o' => new Loud('thrown away'), 'x' => fails()]; } catch (Exception $e) { echo "  ", $e->getMessage(), "\n"; }
var_dump(isset($never));

echo "constants and defaults\n";
class Settings
{
    const NAME = 'n';
    const ALL = ['name' => self::NAME, 'one' => 1, 'deep' => ['x' => self::NAME . '!', 'y' => 2]];
    public array $own = ['kind' => self::class, 'fixed' => 3, 'again' => self::ALL];
    public static array $shared = ['kind' => self::NAME, 5 => 'five', 'six'];
    public function with(array $options = ['name' => self::NAME, 'on' => true]) { return $options + ['this' => $this::class, 'z' => 1]; }
}
echo json_encode([Settings::ALL, (new Settings)->own, Settings::$shared, (new Settings)->with(), (new Settings)->with(['z' => 0])]), "\n";
function statics() { static $s = ['a' => M_PI, 'b' => 1]; $s['b']++; return $s; }
statics(); echo json_encode(statics()), "\n";

echo "spread and pick\n";
$more = ['a' => 1, 'z' => 26];
echo json_encode([['a' => $x, ...$more, 'b' => $x], [...$more, 'a' => $x]]), "\n";
['id' => $id, 'name' => $name] = ['id' => $x, 'name' => 'n']; echo $id, $name, "\n";
extract(['p' => $x, 'q' => 1]); echo $p, $q, "\n";
echo json_encode(array_map(fn ($n) => ['n' => $n, 'even' => $n % 2 === 0], [1, 2])), "\n";
echo serialize(['f' => 1.0 * $v, 'n' => null, 't' => $x === 'v']), "\n";
debug_zval_refcount: echo "done\n";
--EXPECT--
values
array(6) {
  ["id"]=>
  int(1)
  ["name"]=>
  string(1) "a"
  ["type"]=>
  string(4) "text"
  ["tags"]=>
  array(1) {
    [0]=>
    string(1) "x"
  }
  ["on"]=>
  bool(true)
  ["n"]=>
  NULL
}
bool(true)
bool(false)
array(8) {
  [0]=>
  string(2) "id"
  [1]=>
  string(4) "name"
  [2]=>
  string(4) "type"
  [3]=>
  string(4) "tags"
  [4]=>
  string(2) "on"
  [5]=>
  string(1) "n"
  [6]=>
  string(4) "more"
  [7]=>
  int(0)
}
int(1)
order
  <b>
  <a>
  <d>
{"b":1,"k":5,"a":2,"c":{"d":3,"e":4}}
numbers
  [Implicit conversion from float 1.5 to int loses precision on line 31]
  [Using null as an array offset is deprecated, use an empty string instead on line 31]
array(6) {
  [5]=>
  string(1) "v"
  [6]=>
  string(1) "v"
  ["k"]=>
  string(1) "v"
  [7]=>
  string(1) "v"
  [2]=>
  int(1)
  [8]=>
  int(0)
}
array(2) {
  [-3]=>
  string(1) "v"
  [-2]=>
  string(1) "v"
}
array(2) {
  [7]=>
  string(1) "v"
  [8]=>
  string(1) "v"
}
array(1) {
  [1]=>
  string(1) "v"
}
array(2) {
  [1]=>
  string(1) "v"
  [2]=>
  string(1) "v"
}
array(1) {
  [""]=>
  string(1) "v"
}
{"3":"v","z":1,"4":"w"}
bool(true)
["v","v",1]
Cannot add element to the array as the next element is already occupied
Cannot add element to the array as the next element is already occupied
twice
  <first>
  <second>
array(2) {
  ["a"]=>
  int(2)
  ["b"]=>
  int(1)
}
array(1) {
  ["a"]=>
  string(1) "v"
}
array(1) {
  [1]=>
  string(4) "last"
}
array(1) {
  ["a"]=>
  int(2)
}
  <b>
  ~replaced
  <c>
undefined
  [Undefined variable $nothing on line 45]
  [Undefined variable $nowhere on line 48]
  <d>
array(4) {
  ["a"]=>
  NULL
  ["b"]=>
  int(1)
  ["c"]=>
  NULL
  ["d"]=>
  int(4)
}
  [Undefined variable $none on line 53]
  [Undefined variable $value on line 53]
  [Undefined variable $key on line 53]
array(3) {
  ["a"]=>
  NULL
  [""]=>
  NULL
  ["c"]=>
  int(1)
}
a handler that throws
  ~in an array that never was
  caught Undefined variable $gone
references
[{"v":1,"r":2,"w":["o"]},["o","later"]]
{"v":1,"k":0}
who holds what
  still there
  ~held
  gone
  ~temporary
  end
  ~second
  <argument>
  ~argument
  after
  ~statement
  after
  ~counted
2
  ~condition
  in
the same place again
[{"i":0,"inner":{"j":0,"k":"fixed0"},"list":{"0":0,"x":0}},{"i":1,"inner":{"j":2,"k":"fixed1"},"list":{"0":1,"x":1}},{"i":2,"inner":{"j":4,"k":"fixed2"},"list":{"0":2,"x":2}}]
{"before":{"before":{"before":[],"i":0},"i":1},"i":2}
large
[{"a":1,"c":1,"d":4,"e":1,"f":6,"g":1,"h":8,"i":1,"j":10,"l":12,"m":13,"b":"again"},false,12,2,1,false]
{"a":"a1","b":"b2","c":"c1","d":"d4","e":"e1","f":"f6","g":"g1","h":"h8","i":"i1","j":"j10","k":"k1","l":"l12","late":"late1"}
generators and exceptions
{"first":"A","k":0,"second":"B","o":{"name":"generated"}}
  ~generated
B
  left
  ~thrown away
  no
bool(false)
constants and defaults
[{"name":"n","one":1,"deep":{"x":"n!","y":2}},{"kind":"Settings","fixed":3,"again":{"name":"n","one":1,"deep":{"x":"n!","y":2}}},{"kind":"n","5":"five","6":"six"},{"name":"n","on":true,"this":"Settings","z":1},{"z":0,"this":"Settings"}]
{"a":3.141592653589793,"b":3}
spread and pick
[{"a":1,"z":26,"b":"v"},{"a":"v","z":26}]
vn
v1
[{"n":1,"even":false},{"n":2,"even":true}]
a:3:{s:1:"f";d:1;s:1:"n";N;s:1:"t";b:1;}
done
