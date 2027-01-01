--TEST--
Properties with a name from a variable, sent by value and by reference
--FILE--
<?php
// Every send is made in a loop, so that the interpreter loop runs it.
#[AllowDynamicProperties]
class Config
{
    public string $name = 'app';
    protected ?int $size = 1;
    private array $list = ['a' => ['b' => 1]];
    public $plain = [1];
    public readonly string $fixed;
    public private(set) string $guarded = 'guarded';
    public string $hooked { get => 'hook'; set { echo "set $value\n"; } }
    public int $late;
    public $unset = 'unset';
    public static $static = 'static';
    public ?Config $next = null;

    public function __construct() { $this->fixed = 'fixed'; unset($this->unset); }
    public function change(&$value, string $name) { $value = is_array($value) ? [...$value, $name] : (is_int($value) ? $value + 1 : $value . '!'); }
    public function typed(string &$value) { $value .= '?'; }
    public function byValue($value, string $name = '') { return json_encode($value) . $name; }
    public function keep(&$value) { static $kept = []; $kept[] = &$value; return count($kept); }
    public function all(array $names) { foreach ($names as $name) { $this->change($this->{$name}, $name); } }
    public function values(array $names) { $all = ''; foreach ($names as $name) { $all .= $this->byValue($this->{$name}, $name); } return $all; }
    public function deep($name) { for ($i = 0; $i < 2; $i++) { $this->change($this->{$name}['a']['b'], 'x'); $this->change($this->{$name}['new'], 'y'); $this->change($this->next->{'plain'}, 'z'); } return $this->byValue($this->{$name}['a']['b']); }
}
class Child extends Config
{
    private array $list = ['child'];
    public function own(array $names) { foreach ($names as $name) { $this->change($this->{$name}, $name); } return $this->values($names) . json_encode($this->list); }
}
class Magic
{
    private $data = ['a' => 1]; private $hidden = 2;
    public function __get($name) { echo "get $name\n"; return $this->data[$name] ?? null; }
    public function inside($name) { change($this->{$name}); return value($this->{$name}); }
}
class MagicReference
{
    private $data = ['a' => 1];
    public function &__get($name) { echo "get &$name\n"; return $this->data[$name]; }
}
function change(&$value) { $value = 'changed'; }
function value($value) { return json_encode($value); }
function attempt($label, $call)
{
    for ($i = 0; $i < 2; $i++) {
        try { echo $label, ' ', json_encode($call()), "\n"; } catch (Throwable $e) { echo $label, ' ', get_class($e), ': ', $e->getMessage(), "\n"; }
    }
}
set_error_handler(function ($level, $message) { echo "warning: $message\n"; return true; });

$config = new Config; $config->next = new Config; $copy = clone $config;
$config->all(['name', 'size', 'list', 'plain', 'name', 'size', 'list', 'plain']);
echo $config->values(['name', 'size', 'list', 'plain', 'next']), "\n", $copy->values(['name', 'size', 'list', 'plain']), "\n";
$before = clone $config;
$config->keep($config->{'name'}); $shared = clone $config;
$config->all(['name', 'name']);
echo $before->name, ' ', $shared->name, ' ', $config->name, "\n";
echo $config->deep('list'), "\n", $config->values(['list', 'next']), "\n";
$child = new Child;
echo $child->own(['name', 'size', 'list', 'name']), "\n"; $child->all(['list', 'plain']); var_dump($child);
foreach (['name', 'fixed', 'guarded', 'hooked', 'late', 'unset', 'size', 'list', 'missing', '', "\0x", '5', 5, 1.5, true] as $name) {
    $fresh = new Config;
    $label = json_encode($name);
    attempt("by reference $label", function () use ($fresh, $name) { change($fresh->{$name}); return null; });
    attempt("by value $label", fn() => value($fresh->{$name}));
    attempt("typed $label", fn() => $fresh->typed($fresh->{$name}));
    attempt("built-in $label", fn() => [is_string($fresh->{$name}), strlen($fresh->{$name})]);
    attempt("sort $label", fn() => array_push($fresh->{$name}, 1));
}
foreach (['a', 'b', 'hidden'] as $name) {
    $magic = new Magic; $reference = new MagicReference;
    attempt("magic $name", function () use ($magic, $name) { change($magic->{$name}); return value($magic->{$name}); });
    attempt("magic inside $name", fn() => $magic->inside($name));
    attempt("magic reference $name", function () use ($reference, $name) { change($reference->{$name}); return value($reference->{$name}); });
}
$object = new stdClass; $object->{'5'} = 'five'; $object->x = [1]; $none = null; $text = 'text';
foreach (['5', 'x', 'made'] as $name) {
    attempt("object $name", function () use ($object, $name) { $kept = clone $object; change($object->{$name}); return [$object, $kept, value($object->{$name})]; });
    attempt("null $name", function () use (&$none, $name) { return value($none->{$name}); });
    attempt("null by reference $name", function () use (&$none, $name) { change($none->{$name}); });
    attempt("text $name", function () use ($text, $name) { change($text->{$name}); });
}
$ghost = (new ReflectionClass(Config::class))->newLazyGhost(function ($made) { echo "made\n"; $made->__construct(); });
foreach (['name', 'name'] as $name) { change($ghost->{$name}); echo value($ghost->{$name}), "\n"; }
$names = ['name' => 'plain']; for ($i = 0; $i < 2; $i++) { $config->change($config->{$names['name']}, "n$i"); $config->change($config->{'pl' . 'ain'}, "c$i"); }
echo value($config->plain), "\n";
--EXPECT--
"app!!"name3size{"a":{"b":1},"0":"list","1":"list"}list[1,"plain","plain"]plain{"name":"app","plain":[1],"fixed":"fixed","guarded":"guarded","hooked":"hook","next":null}next
"app"name1size{"a":{"b":1}}list[1]plain
app!! app!!!! app!!!!
3
{"a":{"b":3},"0":"list","1":"list","new":"!!"}list{"name":"app","plain":[1,"z","z"],"fixed":"fixed","guarded":"guarded","hooked":"hook","next":null}next
"app!!"name2size{"a":{"b":1}}list"app!!"name["child","list"]
object(Child)#7 (8) {
  ["name"]=>
  string(5) "app!!"
  ["size":protected]=>
  int(2)
  ["list":"Config":private]=>
  array(2) {
    ["a"]=>
    array(1) {
      ["b"]=>
      int(1)
    }
    [0]=>
    string(4) "list"
  }
  ["plain"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    string(5) "plain"
  }
  ["fixed"]=>
  string(5) "fixed"
  ["guarded"]=>
  string(7) "guarded"
  ["late"]=>
  uninitialized(int)
  ["next"]=>
  NULL
  ["list":"Child":private]=>
  array(2) {
    [0]=>
    string(5) "child"
    [1]=>
    string(4) "list"
  }
}
by reference "name" null
by reference "name" null
by value "name" "\"changed\""
by value "name" "\"changed\""
typed "name" null
typed "name" null
built-in "name" [true,9]
built-in "name" [true,9]
sort "name" sort "name" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
sort "name" sort "name" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
by reference "fixed" by reference "fixed" Error: Cannot indirectly modify readonly property Config::$fixed
by reference "fixed" by reference "fixed" Error: Cannot indirectly modify readonly property Config::$fixed
by value "fixed" "\"fixed\""
by value "fixed" "\"fixed\""
typed "fixed" typed "fixed" Error: Cannot indirectly modify readonly property Config::$fixed
typed "fixed" typed "fixed" Error: Cannot indirectly modify readonly property Config::$fixed
built-in "fixed" [true,5]
built-in "fixed" [true,5]
sort "fixed" sort "fixed" Error: Cannot indirectly modify readonly property Config::$fixed
sort "fixed" sort "fixed" Error: Cannot indirectly modify readonly property Config::$fixed
by reference "guarded" by reference "guarded" Error: Cannot indirectly modify private(set) property Config::$guarded from global scope
by reference "guarded" by reference "guarded" Error: Cannot indirectly modify private(set) property Config::$guarded from global scope
by value "guarded" "\"guarded\""
by value "guarded" "\"guarded\""
typed "guarded" typed "guarded" Error: Cannot indirectly modify private(set) property Config::$guarded from global scope
typed "guarded" typed "guarded" Error: Cannot indirectly modify private(set) property Config::$guarded from global scope
built-in "guarded" [true,7]
built-in "guarded" [true,7]
sort "guarded" sort "guarded" Error: Cannot indirectly modify private(set) property Config::$guarded from global scope
sort "guarded" sort "guarded" Error: Cannot indirectly modify private(set) property Config::$guarded from global scope
by reference "hooked" by reference "hooked" Error: Indirect modification of Config::$hooked is not allowed
by reference "hooked" by reference "hooked" Error: Indirect modification of Config::$hooked is not allowed
by value "hooked" "\"hook\""
by value "hooked" "\"hook\""
typed "hooked" typed "hooked" Error: Indirect modification of Config::$hooked is not allowed
typed "hooked" typed "hooked" Error: Indirect modification of Config::$hooked is not allowed
built-in "hooked" [true,4]
built-in "hooked" [true,4]
sort "hooked" sort "hooked" Error: Indirect modification of Config::$hooked is not allowed
sort "hooked" sort "hooked" Error: Indirect modification of Config::$hooked is not allowed
by reference "late" by reference "late" Error: Cannot access uninitialized non-nullable property Config::$late by reference
by reference "late" by reference "late" Error: Cannot access uninitialized non-nullable property Config::$late by reference
by value "late" by value "late" Error: Typed property Config::$late must not be accessed before initialization
by value "late" by value "late" Error: Typed property Config::$late must not be accessed before initialization
typed "late" typed "late" Error: Cannot access uninitialized non-nullable property Config::$late by reference
typed "late" typed "late" Error: Cannot access uninitialized non-nullable property Config::$late by reference
built-in "late" built-in "late" Error: Typed property Config::$late must not be accessed before initialization
built-in "late" built-in "late" Error: Typed property Config::$late must not be accessed before initialization
sort "late" sort "late" Error: Cannot access uninitialized non-nullable property Config::$late by reference
sort "late" sort "late" Error: Cannot access uninitialized non-nullable property Config::$late by reference
by reference "unset" null
by reference "unset" null
by value "unset" "\"changed\""
by value "unset" "\"changed\""
typed "unset" null
typed "unset" null
built-in "unset" [true,9]
built-in "unset" [true,9]
sort "unset" sort "unset" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
sort "unset" sort "unset" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
by reference "size" by reference "size" Error: Cannot access protected property Config::$size
by reference "size" by reference "size" Error: Cannot access protected property Config::$size
by value "size" by value "size" Error: Cannot access protected property Config::$size
by value "size" by value "size" Error: Cannot access protected property Config::$size
typed "size" typed "size" Error: Cannot access protected property Config::$size
typed "size" typed "size" Error: Cannot access protected property Config::$size
built-in "size" built-in "size" Error: Cannot access protected property Config::$size
built-in "size" built-in "size" Error: Cannot access protected property Config::$size
sort "size" sort "size" Error: Cannot access protected property Config::$size
sort "size" sort "size" Error: Cannot access protected property Config::$size
by reference "list" by reference "list" Error: Cannot access private property Config::$list
by reference "list" by reference "list" Error: Cannot access private property Config::$list
by value "list" by value "list" Error: Cannot access private property Config::$list
by value "list" by value "list" Error: Cannot access private property Config::$list
typed "list" typed "list" Error: Cannot access private property Config::$list
typed "list" typed "list" Error: Cannot access private property Config::$list
built-in "list" built-in "list" Error: Cannot access private property Config::$list
built-in "list" built-in "list" Error: Cannot access private property Config::$list
sort "list" sort "list" Error: Cannot access private property Config::$list
sort "list" sort "list" Error: Cannot access private property Config::$list
by reference "missing" null
by reference "missing" null
by value "missing" "\"changed\""
by value "missing" "\"changed\""
typed "missing" null
typed "missing" null
built-in "missing" [true,9]
built-in "missing" [true,9]
sort "missing" sort "missing" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
sort "missing" sort "missing" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
by reference "" null
by reference "" null
by value "" "\"changed\""
by value "" "\"changed\""
typed "" null
typed "" null
built-in "" [true,9]
built-in "" [true,9]
sort "" sort "" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
sort "" sort "" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
by reference "\u0000x" by reference "\u0000x" Error: Cannot access property starting with "\0"
by reference "\u0000x" by reference "\u0000x" Error: Cannot access property starting with "\0"
by value "\u0000x" by value "\u0000x" Error: Cannot access property starting with "\0"
by value "\u0000x" by value "\u0000x" Error: Cannot access property starting with "\0"
typed "\u0000x" typed "\u0000x" Error: Cannot access property starting with "\0"
typed "\u0000x" typed "\u0000x" Error: Cannot access property starting with "\0"
built-in "\u0000x" built-in "\u0000x" Error: Cannot access property starting with "\0"
built-in "\u0000x" built-in "\u0000x" Error: Cannot access property starting with "\0"
sort "\u0000x" sort "\u0000x" Error: Cannot access property starting with "\0"
sort "\u0000x" sort "\u0000x" Error: Cannot access property starting with "\0"
by reference "5" null
by reference "5" null
by value "5" "\"changed\""
by value "5" "\"changed\""
typed "5" null
typed "5" null
built-in "5" [true,9]
built-in "5" [true,9]
sort "5" sort "5" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
sort "5" sort "5" TypeError: array_push(): Argument #1 ($array) must be of type array, string given
by reference 5 null
by reference 5 null
by value 5 "\"changed\""
by value 5 "\"changed\""
typed 5 null
typed 5 null
built-in 5 [true,9]
built-in 5 [true,9]
sort 5 sort 5 TypeError: array_push(): Argument #1 ($array) must be of type array, string given
sort 5 sort 5 TypeError: array_push(): Argument #1 ($array) must be of type array, string given
by reference 1.5 null
by reference 1.5 null
by value 1.5 "\"changed\""
by value 1.5 "\"changed\""
typed 1.5 null
typed 1.5 null
built-in 1.5 [true,9]
built-in 1.5 [true,9]
sort 1.5 sort 1.5 TypeError: array_push(): Argument #1 ($array) must be of type array, string given
sort 1.5 sort 1.5 TypeError: array_push(): Argument #1 ($array) must be of type array, string given
by reference true null
by reference true null
by value true "\"changed\""
by value true "\"changed\""
typed true null
typed true null
built-in true [true,9]
built-in true [true,9]
sort true sort true TypeError: array_push(): Argument #1 ($array) must be of type array, string given
sort true sort true TypeError: array_push(): Argument #1 ($array) must be of type array, string given
magic a get a
warning: Indirect modification of overloaded property Magic::$a has no effect
get a
"1"
magic a get a
warning: Indirect modification of overloaded property Magic::$a has no effect
get a
"1"
magic inside a get a
warning: Indirect modification of overloaded property Magic::$a has no effect
get a
"1"
magic inside a get a
warning: Indirect modification of overloaded property Magic::$a has no effect
get a
"1"
magic reference a get &a
get &a
"\"changed\""
magic reference a get &a
get &a
"\"changed\""
magic b get b
warning: Indirect modification of overloaded property Magic::$b has no effect
get b
"null"
magic b get b
warning: Indirect modification of overloaded property Magic::$b has no effect
get b
"null"
magic inside b get b
warning: Indirect modification of overloaded property Magic::$b has no effect
get b
"null"
magic inside b get b
warning: Indirect modification of overloaded property Magic::$b has no effect
get b
"null"
magic reference b get &b
get &b
"\"changed\""
magic reference b get &b
get &b
"\"changed\""
magic hidden get hidden
warning: Indirect modification of overloaded property Magic::$hidden has no effect
get hidden
"null"
magic hidden get hidden
warning: Indirect modification of overloaded property Magic::$hidden has no effect
get hidden
"null"
magic inside hidden "\"changed\""
magic inside hidden "\"changed\""
magic reference hidden get &hidden
get &hidden
"\"changed\""
magic reference hidden get &hidden
get &hidden
"\"changed\""
object 5 [{"5":"changed","x":[1]},{"5":"five","x":[1]},"\"changed\""]
object 5 [{"5":"changed","x":[1]},{"5":"changed","x":[1]},"\"changed\""]
null 5 warning: Attempt to read property "5" on null
"null"
null 5 warning: Attempt to read property "5" on null
"null"
null by reference 5 null by reference 5 Error: Attempt to modify property "5" on null
null by reference 5 null by reference 5 Error: Attempt to modify property "5" on null
text 5 text 5 Error: Attempt to modify property "5" on string
text 5 text 5 Error: Attempt to modify property "5" on string
object x [{"5":"changed","x":"changed"},{"5":"changed","x":[1]},"\"changed\""]
object x [{"5":"changed","x":"changed"},{"5":"changed","x":"changed"},"\"changed\""]
null x warning: Attempt to read property "x" on null
"null"
null x warning: Attempt to read property "x" on null
"null"
null by reference x null by reference x Error: Attempt to modify property "x" on null
null by reference x null by reference x Error: Attempt to modify property "x" on null
text x text x Error: Attempt to modify property "x" on string
text x text x Error: Attempt to modify property "x" on string
object made [{"5":"changed","x":"changed","made":"changed"},{"5":"changed","x":"changed"},"\"changed\""]
object made [{"5":"changed","x":"changed","made":"changed"},{"5":"changed","x":"changed","made":"changed"},"\"changed\""]
null made warning: Attempt to read property "made" on null
"null"
null made warning: Attempt to read property "made" on null
"null"
null by reference made null by reference made Error: Attempt to modify property "made" on null
null by reference made null by reference made Error: Attempt to modify property "made" on null
text made text made Error: Attempt to modify property "made" on string
text made text made Error: Attempt to modify property "made" on string
made
"changed"
"changed"
[1,"plain","plain","n0","c0","n1","c1"]
