--TEST--
Functions that return by reference hand over the variable, or a copy of it, as the call asks
--FILE--
<?php
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));
// Every call is made in a function and more than once, so that the loop runs it.
#[AllowDynamicProperties]
class Store
{
    public $list = ['a' => 1, 'b' => [1, 2]];
    private ?string $text = 'text';
    public int $count = 1;
    public ?Store $next = null;
    public readonly array $fixed;
    public static $shared = [1];
    public $unset = 'x';
    public int $late;
    public string $hooked { get => 'hook'; }
    public array $hookedByReference = [] { &get => $this->hookedByReference; }

    public function __construct() { $this->fixed = [1]; }
    public function &all() { return $this->list; }
    public function &at($key) { return $this->list[$key]; }
    public function &deep($a, $b) { return $this->list[$a][$b]; }
    public function &text(): ?string { return $this->text; }
    public function &count(): int { return $this->count; }
    public function &next(): ?self { return $this->next; }
    public function &wrong(): array { return $this->count; }
    public function &undefined() { return $this->missing; }
    public function &property($name) { return $this->$name; }
    public function &late() { return $this->late; }
    public function &fixed() { return $this->fixed; }
    public function &hook() { return $this->hooked; }
    public function &hookReference() { return $this->hookedByReference; }
    public static function &shared() { return self::$shared; }
    public function &literal() { return 5; }
    public function &call() { return strtoupper('a'); }
    public function &through() { return $this->all(); }
    public function &nothing() { }
    public function &empty() { return; }
    public function &finally() { try { return $this->list; } finally { $this->list['f'] = ($this->list['f'] ?? 0) + 1; } }
    public function &local() { $local = [1, 2]; return $local; }
    public function &static() { static $kept = 0; $kept++; return $kept; }
    public function &parameter(&$value) { return $value; }
    public function &loop() { foreach ($this->list as $key => &$value) { return $value; } }
    public function &global() { global $global; return $global; }
}
class Plain
{
    public $number = 1;
    public function &float(): float { return $this->number; }
    public function &string(): ?string { return $this->number; }
}
class Magic
{
    private $data = ['a' => [1]];
    public function &__get($name) { echo "get $name\n"; return $this->data[$name]; }
    public function &read($name) { return $this->$name; }
}
class ByValue
{
    private $data = ['a' => [1]];
    public function __get($name) { echo "value $name\n"; return $this->data[$name]; }
    public function &read($name) { return $this->$name; }
}
class Loud
{
    public function __construct(public string $name) {}
    public function __destruct() { echo "gone {$this->name}\n"; }
}
class Holder
{
    public $held;
    public function &replace($name) { $this->held = new Loud($name); return $this->held; }
    public function &own($name) { $own = new Loud($name); return $own; }
}
function show($label, $value) { echo $label, ' ', json_encode($value), "\n"; }
function byValue($value) { $value[] = 'copy'; return count($value); }
function byReference(&$value) { $value['added'] = true; }
function attempt($label, $call)
{
    for ($i = 0; $i < 2; $i++) {
        try {
            show($label, $call());
        } catch (Throwable $e) {
            echo $label, ' ', get_class($e), ': ', $e->getMessage(), ' line ', $e->getLine(), "\n";
            foreach ($e->getTrace() as $at) { echo '  ', $at['class'] ?? '', $at['type'] ?? '', $at['function'], ' line ', $at['line'] ?? '-', "\n"; }
        }
    }
}

function copies()
{
    $store = new Store;
    for ($i = 0; $i < 3; $i++) {
        $copy = $store->all();
        $copy['copied'] = $i;
        $element = $store->at('b');
        $element[] = $i;
    }
    show('copies', [$store->list, $copy, $element]);
}
function bindings()
{
    $store = new Store;
    for ($i = 0; $i < 3; $i++) {
        $all = &$store->all();
        $all['bound'] = $i;
        $new = &$store->at("new$i");
        $new = $i;
        $deep = &$store->deep('b', 1);
        $deep++;
        unset($all, $new, $deep);
    }
    show('bindings', $store->list);
    $copy = $store->list;
    $bound = &$store->at('a');
    $bound = 'changed';
    show('copy on write', [$copy['a'], $store->list['a']]);
    $again = $store->list;
    $bound = 'shared';
    show('shared element', [$again['a'], $store->list['a']]);
}
function arguments()
{
    $store = new Store;
    for ($i = 0; $i < 2; $i++) {
        show('by value', byValue($store->all()));
        byReference($store->all());
        show('by reference', $store->list);
        show('built-in', [count($store->all()), array_pop($store->all())]);
        show('read on', [$store->at('a') + 1, $store->all()['a'] ?? null, "{$store->at('a')}"]);
    }
    foreach ($store->all() as $key => $value) { $store->list["seen $key"] = 1; }
    foreach ($store->all() as $key => &$value) { $value = $key; }
    unset($value);
    show('foreach', $store->all());
}
function typed()
{
    $store = new Store;
    for ($i = 0; $i < 3; $i++) {
        $text = $store->text();
        $bound = &$store->text();
        $bound .= $i;
        $count = &$store->count();
        $count += 2;
        try { $count = 'word'; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
        unset($bound, $count);
        show('typed', [$text, $store->text(), $store->count(), $store->next()?->count]);
    }
    $store->next = new Store;
    for ($i = 0; $i < 2; $i++) { show('next', $store->next()->next()); }
    $next = &$store->next();
    $next = null;
    show('next', $store->next);
}
function others()
{
    $store = new Store;
    for ($i = 0; $i < 3; $i++) {
        $static = &$store->static();
        $static += 10;
        $local = &$store->local();
        $local[] = $i;
        $mine = 1;
        $same = &$store->parameter($mine);
        $same++;
        $shared = &Store::shared();
        $shared[] = $i;
        $global = &$store->global();
        $global = $i;
        $first = &$store->loop();
        $first = "first $i";
        unset($first);
        show('others', [$static, $local, $mine, Store::$shared, $GLOBALS['global'], $store->list]);
        show('finally', [$store->finally(), $store->list['f']]);
    }
    $result = $store->through();
    show('through', $result);
    show('callbacks', array_map([$store, 'at'], ['a', 'b', 'c']));
    show('call_user_func', call_user_func([$store, 'all']));
    $all = $store->all(...);
    show('closure', $all());
}
function unused()
{
    $holder = new Holder;
    for ($i = 0; $i < 3; $i++) {
        echo "statement $i\n";
        $holder->replace("held $i");
        $holder->own("own $i");
        echo "assigned $i\n";
        $own = $holder->own("kept $i");
        $held = &$holder->replace("bound $i");
        $held = null;
        echo "end $i\n";
    }
}

function readers()
{
    $store = new Store; $all = [];
    for ($i = 0; $i < 3; $i++) {
        $all = [
            $store->all()['a'] . $store->at('a'), (string) $store->text(), $store->text() . 'x', 'x' . $store->text(), (bool) $store->count(), !$store->count(),
            $store->count() ? 'yes' : 'no', count($store->all()), is_array($store->all()), strlen($store->text()), str_repeat($store->text(), $store->count()),
            implode(',', array_keys($store->all())), $store->count() + $store->count++, $store->count() + ++$store->count, max($store->count(), $store->count++),
        ];
        [$first, $kept] = [$store->all(), $store->all()]; $first[] = 'own'; $store->list["round $i"] = $store->at('a');
        $sorted = $store->all(); sort($store->at('b')); array_push($store->at('b'), $i); preg_match('/e/', 'text', $store->at('match'));
        $chain = $same = $store->at('b'); $same[] = 'same';
        $closure = function () use ($store) { return $store->all(); }; $arrow = fn &() => $store->at('a');
        $slot = &$arrow(); $slot++; unset($slot); $value = $closure(); $value['a'] = 'mine';
        if ($store->at('none')) { echo 'not null'; } echo $store->text(), $store->count(), "\n";
    }
    show('readers', [$all, $first, $kept, $sorted, $chain, $same, $store->list]);
}

copies();
readers();
bindings();
arguments();
typed();
others();
unused();

$store = new Store;
attempt('undefined', fn() => $store->undefined());
show('made', array_key_exists('missing', get_object_vars($store)));
attempt('named', fn() => $store->property('list'));
$plain = new Plain;
attempt('int as float', fn() => $plain->float());
attempt('float as string', fn() => $plain->string());
var_dump($plain);
attempt('wrong', fn() => $store->wrong());
attempt('late', fn() => $store->late());
attempt('readonly', fn() => $store->fixed());
attempt('hook', fn() => $store->hook());
attempt('hook by reference', fn() => $store->hookReference());
attempt('literal', fn() => $store->literal());
attempt('call', fn() => $store->call());
attempt('nothing', fn() => $store->nothing());
attempt('empty', fn() => $store->empty());
attempt('magic', fn() => (new Magic)->read('a'));
attempt('magic missing', fn() => (new Magic)->read('b'));
attempt('by value', fn() => (new ByValue)->read('a'));
$magic = new Magic;
for ($i = 0; $i < 2; $i++) { $data = &$magic->read('a'); $data[] = $i; unset($data); }
show('magic bound', $magic->a);

set_error_handler(function ($level, $message, $file, $line) {
    echo "handler: $message line $line\n";
    throw new RuntimeException($message);
});
attempt('thrown notice', fn() => $store->literal());
attempt('thrown warning', fn() => (new ByValue)->read('a'));
echo "done\n";
--EXPECT--
copies [{"a":1,"b":[1,2]},{"a":1,"b":[1,2],"copied":2},[1,2,2]]
text4
text7
text10
readers [["33","text","textx","xtext",true,false,"yes",6,true,4,"texttexttexttexttexttexttext","a,b,round 0,match,none,round 1",15,18,10],{"a":3,"b":[0,1,2,1],"round 0":1,"match":["e"],"none":null,"round 1":2,"0":"own"},{"a":3,"b":[0,1,2,1],"round 0":1,"match":["e"],"none":null,"round 1":2},{"a":3,"b":[0,1,2,1],"round 0":1,"match":["e"],"none":null,"round 1":2,"round 2":3},[0,1,1,2,2],[0,1,1,2,2,"same"],{"a":4,"b":[0,1,1,2,2],"round 0":1,"match":["e"],"none":null,"round 1":2,"round 2":3}]
bindings {"a":1,"b":[1,5],"bound":2,"new0":0,"new1":1,"new2":2}
copy on write [1,"changed"]
shared element ["shared","shared"]
by value 3
by reference {"a":1,"b":[1,2],"added":true}
built-in [3,true]
read on [2,1,"1"]
by value 3
by reference {"a":1,"b":[1,2],"added":true}
built-in [3,true]
read on [2,1,"1"]
foreach {"a":"a","b":"b","seen a":"seen a","seen b":"seen b"}
Cannot assign string to reference held by property Store::$count of type int
typed ["text","text0",3,null]
Cannot assign string to reference held by property Store::$count of type int
typed ["text0","text01",5,null]
Cannot assign string to reference held by property Store::$count of type int
typed ["text01","text012",7,null]
next null
next null
next null
others [11,[1,2,0],2,[1,0],0,{"a":"first 0","b":[1,2]}]
finally [{"a":"first 0","b":[1,2],"f":1},1]
others [22,[1,2,1],2,[1,0,1],1,{"a":"first 1","b":[1,2],"f":1}]
finally [{"a":"first 1","b":[1,2],"f":2},2]
others [33,[1,2,2],2,[1,0,1,2],2,{"a":"first 2","b":[1,2],"f":2}]
finally [{"a":"first 2","b":[1,2],"f":3},3]
through {"a":"first 2","b":[1,2],"f":3}
callbacks ["first 2",[1,2],null]
call_user_func {"a":"first 2","b":[1,2],"f":3,"c":null}
closure {"a":"first 2","b":[1,2],"f":3,"c":null}
statement 0
gone own 0
assigned 0
gone held 0
gone bound 0
end 0
statement 1
gone own 1
assigned 1
gone kept 0
gone held 1
gone bound 1
end 1
statement 2
gone own 2
assigned 2
gone kept 1
gone held 2
gone bound 2
end 2
gone kept 2
undefined null
undefined null
made true
named {"a":1,"b":[1,2]}
named {"a":1,"b":[1,2]}
int as float 1
int as float 1
float as string "1"
float as string "1"
object(Plain)#5 (1) {
  ["number"]=>
  string(1) "1"
}
wrong TypeError: Store::wrong(): Return value must be of type array, int returned line 25
  Store->wrong line 233
  {closure:FILE:233} line 81
  attempt line 233
wrong TypeError: Store::wrong(): Return value must be of type array, int returned line 25
  Store->wrong line 233
  {closure:FILE:233} line 81
  attempt line 233
late Error: Cannot access uninitialized non-nullable property Store::$late by reference line 28
  Store->late line 234
  {closure:FILE:234} line 81
  attempt line 234
late Error: Cannot access uninitialized non-nullable property Store::$late by reference line 28
  Store->late line 234
  {closure:FILE:234} line 81
  attempt line 234
readonly Error: Cannot indirectly modify readonly property Store::$fixed line 29
  Store->fixed line 235
  {closure:FILE:235} line 81
  attempt line 235
readonly Error: Cannot indirectly modify readonly property Store::$fixed line 29
  Store->fixed line 235
  {closure:FILE:235} line 81
  attempt line 235
hook Error: Indirect modification of Store::$hooked is not allowed line 30
  Store->hook line 236
  {closure:FILE:236} line 81
  attempt line 236
hook Error: Indirect modification of Store::$hooked is not allowed line 30
  Store->hook line 236
  {closure:FILE:236} line 81
  attempt line 236
hook by reference []
hook by reference []

Notice: Only variable references should be returned by reference in FILE on line 33
literal 5

Notice: Only variable references should be returned by reference in FILE on line 33
literal 5

Notice: Only variable references should be returned by reference in FILE on line 34
call "A"

Notice: Only variable references should be returned by reference in FILE on line 34
call "A"

Notice: Only variable references should be returned by reference in FILE on line 36
nothing null

Notice: Only variable references should be returned by reference in FILE on line 36
nothing null

Notice: Only variable references should be returned by reference in FILE on line 37
empty null

Notice: Only variable references should be returned by reference in FILE on line 37
empty null
get a
magic [1]
get a
magic [1]
get b
magic missing null
get b
magic missing null
value a

Notice: Indirect modification of overloaded property ByValue::$a has no effect in FILE on line 61
by value [1]
value a

Notice: Indirect modification of overloaded property ByValue::$a has no effect in FILE on line 61
by value [1]
get a
get a
get a
magic bound [1,0,1]
handler: Only variable references should be returned by reference line 33
thrown notice RuntimeException: Only variable references should be returned by reference line 251
  {closure:FILE:249} line 33
  Store->literal line 253
  {closure:FILE:253} line 81
  attempt line 253
handler: Only variable references should be returned by reference line 33
thrown notice RuntimeException: Only variable references should be returned by reference line 251
  {closure:FILE:249} line 33
  Store->literal line 253
  {closure:FILE:253} line 81
  attempt line 253
value a
handler: Indirect modification of overloaded property ByValue::$a has no effect line 61
thrown warning RuntimeException: Indirect modification of overloaded property ByValue::$a has no effect line 251
  {closure:FILE:249} line 61
  ByValue->read line 254
  {closure:FILE:254} line 81
  attempt line 254
value a
handler: Indirect modification of overloaded property ByValue::$a has no effect line 61
thrown warning RuntimeException: Indirect modification of overloaded property ByValue::$a has no effect line 251
  {closure:FILE:249} line 61
  ByValue->read line 254
  {closure:FILE:254} line 81
  attempt line 254
done
