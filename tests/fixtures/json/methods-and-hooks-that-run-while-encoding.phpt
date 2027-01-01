--TEST--
json_encode() with jsonSerialize(), property hooks, lazy objects and destructors
--FILE--
<?php
// What json_encode() runs on its way: jsonSerialize(), property hooks, lazy
// initializers, destructors, and what they do to each other.
ob_start(fn($text) => str_replace([__FILE__, __DIR__ . '/'], ['FILE', ''], $text));

class Row implements JsonSerializable
{
    public function __construct(public mixed $value) {}
    public function jsonSerialize(): mixed { return $this->value; }
}
class Loud extends Row
{
    public function jsonSerialize(): mixed { echo '<', json_encode($this->value), '>'; return $this->value; }
}
class Same implements JsonSerializable
{
    public $shown = 1; protected $hidden = 2;
    public function jsonSerialize(): mixed { $this->shown++; return $this; }
}
class Nested implements JsonSerializable
{
    public function __construct(private $inner) {}
    public function jsonSerialize(): mixed { return ['text' => json_encode($this->inner), 'inner' => $this->inner]; }
}
class Itself implements JsonSerializable
{
    public $name = 'itself';
    public function jsonSerialize(): mixed { return [json_encode($this), json_last_error_msg()]; }
}
class Steps implements JsonSerializable
{
    public function jsonSerialize(): Generator { yield 1; yield 2; }
}
class ByReference implements JsonSerializable
{
    public $list = [1, 2];
    public function &jsonSerialize(): mixed { return $this->list; }
}
class Optional implements JsonSerializable
{
    public function jsonSerialize(int $depth = 3, ...$more): mixed { return [$depth, func_get_args()]; }
}
class Released
{
    public function __construct(public $name) {}
    public function __destruct() { echo "[released $this->name]"; }
}
class Releases implements JsonSerializable
{
    public function __construct(private $name) {}
    public function jsonSerialize(): mixed { echo "[row $this->name]"; return new Released($this->name); }
}
class Brief implements JsonSerializable
{
    public function __construct(private $name, private $value = null) {}
    public function jsonSerialize(): mixed { echo "[brief $this->name]"; return $this->value; }
    public function __destruct() { echo "[brief $this->name released]"; }
}
class Makes implements JsonSerializable
{
    public function __construct(private $name) {}
    public function jsonSerialize(): mixed { return new Brief($this->name, [new Brief("$this->name.1", 1), new Brief("$this->name.2", [2])]); }
}
class Hooked
{
    public $plain = 1;
    public string $name = 'x' { get { echo '[hook]'; return strtoupper($this->name); } }
    public Row $row { get => new Loud('from a hook'); }
}
class HookedRow implements JsonSerializable
{
    public string $name { get { echo '[hook of a row]'; return 'name'; } }
    public function jsonSerialize(): mixed { return $this; }
}
class Fails implements JsonSerializable
{
    public function __construct(private $message) {}
    public function jsonSerialize(): mixed { throw new LogicException($this->message); }
}
class FailingHook { public $a { get => throw new DomainException('hook'); } }
class FailsLate
{
    public function __destruct() { throw new RuntimeException('destructor'); }
}
class ReleasesFailing implements JsonSerializable
{
    public function jsonSerialize(): mixed { return new FailsLate; }
}
enum Size: string implements JsonSerializable
{
    case Small = 's';
    public function jsonSerialize(): mixed { return $this->name; }
}
enum Colour: string { case Red = 'r'; }
enum Bare { case One; }

set_error_handler(function ($level, $message) { echo "[$message]"; return true; });

function show($what, $value, ...$options)
{
    echo $what, ': ';
    try {
        $text = json_encode($value, ...$options);
        echo ' ', var_export($text, true), ' ', json_last_error_msg(), "\n";
    } catch (Throwable $error) {
        do {
            echo ' ', get_class($error), ' ', $error->getMessage(), "\n", $error->getTraceAsString(), "\n";
        } while ($error = $error->getPrevious());
        echo json_last_error_msg(), "\n";
    }
}

for ($round = 0; $round < 3; $round++) {
    show('rows', [new Row(1), new Row('two'), new Row([3, new Row(null)])]);
    show('one row', new Row(new Row(new Row($round))));
    show('keys', ['a' => new Row(1.5), 'b' => (object) ['c' => new Row(true)]]);
    show('order', [new Loud(1), new Loud([2, new Loud(3)]), 4]);
    show('pretty', [new Row(['a' => new Row([])])], JSON_PRETTY_PRINT);
    show('itself', [new Same, new Same]);
    show('nested', [new Nested(new Row(1)), new Nested(new Nested('x'))]);
    show('inside itself', new Itself);
    show('generator', [new Steps, new Row(1)]);
    show('by reference', [new ByReference, new Optional]);
    show('released', [new Releases('a'), new Releases('b')]);
    show('made on the way', [new Makes('a'), new Row(0), new Makes('b'), new Brief('last')]);
    show('of two classes', [new Row(1), new Loud(2), new Row(3), new Loud([4]), new Row([[5], ['x' => new Row(6)], [[7]]])]);
    show('as an object', [new Row([1, [2]]), new Row([]), [[]]], JSON_FORCE_OBJECT);
    show('deep', new Row([[[[[[[[[[1]]]]]]]]]]));
    show('deep, refused', new Row([[[[[[[[[[1]]]]]]]]]]), 0, 9);
    show('one array twice', [$same = [1, 2], new Row($same), [$same, new Row([$same])]]);
    show('keys that are no text', [new Row(["\xff" => 1]), 2], JSON_PARTIAL_OUTPUT_ON_ERROR);
    show('hooks', [new Row(1), new Hooked, new Row(2), new HookedRow, new Loud(3)]);
    show('enums', [Size::Small, Colour::Red, new Row(Colour::Red)]);
    show('bare enum', [new Row(1), Bare::One, new Loud(2)]);
    show('bare enum, partial', [new Row(1), Bare::One, new Loud(2)], JSON_PARTIAL_OUTPUT_ON_ERROR);
    show('depth', [new Row([1]), new Loud([[1]])], 0, 2);
    show('depth, partial', [new Row([1]), new Loud([[1]])], JSON_PARTIAL_OUTPUT_ON_ERROR, 2);
    show('not a number', [NAN, new Loud(1)]);
    show('bytes', [new Row("\xff"), new Loud(1)]);
    show('bytes, thrown', [new Row("\xff"), new Loud(1)], JSON_THROW_ON_ERROR);
    show('throws', [new Row(NAN), new Fails('first'), new Fails('second')]);
    show('throws inside', ['a' => [new Nested(new Fails('inner'))]]);
    show('throws, flag', [new Fails('first')], JSON_THROW_ON_ERROR);
    show('throwing hook', [new Row(1), new FailingHook]);
    show('throwing destructor', [new ReleasesFailing, new Loud(1)]);
    show('options to convert', [new Row(1)], '128', true);
    show('unknown option', [new Row(1)], []);
    $loop = new Row(null); $loop->value = [$loop];
    show('recursion', $loop);
    $list = [new Row(1)]; $list[] = &$list;
    show('recursion of an array', $list);
    $reference = new Row('referenced'); $list = [&$reference, &$reference];
    show('references', $list);
    $lazy = (new ReflectionClass(Row::class))->newLazyGhost(function ($row) { echo '[initialized]'; $row->__construct('lazy'); });
    show('lazy', [$lazy]);
    $lazy = (new ReflectionClass(Released::class))->newLazyProxy(function () { echo '[made]'; return new Released('proxied'); });
    show('lazy proxy', [new Row(1), $lazy, new Row(2)]);
    unset($lazy);
    echo "\n";
    $encode = json_encode(...);
    echo $encode([new Row('closure')]), call_user_func('json_encode', new Row('called')), implode(',', array_map('json_encode', [new Row(1), new Row(2)])), "\n";
}
// Variables that jsonSerialize() changes while the list is being written.
class Changes implements JsonSerializable
{
    public function jsonSerialize(): mixed { $GLOBALS['changed'][] = 'added'; $GLOBALS['changed'][2] = 'replaced'; return 1; }
}
$changed = [0, new Changes, 2];
show('a list that changes', $changed);
show('after it', count($changed));
$object = new stdClass; $object->a = new class($object) implements JsonSerializable {
    public function __construct(private $target) {}
    public function jsonSerialize(): mixed { $this->target->b = 'new'; unset($this->target->c); return 1; }
}; $object->b = 'old'; $object->c = 'gone';
show('an object that changes', $object);
--EXPECT--
rows:  '[1,"two",[3,null]]' No error
one row:  '0' No error
keys:  '{"a":1.5,"b":{"c":true}}' No error
order: <1><<3>[2,3]><3> '[1,[2,3],4]' No error
pretty:  '[
    {
        "a": []
    }
]' No error
itself:  '[{"shown":2},{"shown":2}]' No error
nested:  '[{"text":"1","inner":1},{"text":"{\\"text\\":\\"\\\\\\"x\\\\\\"\\",\\"inner\\":\\"x\\"}","inner":{"text":"\\"x\\"","inner":"x"}}]' No error
inside itself:  '[false,"Recursion detected"]' No error
generator:  '[{},1]' No error
by reference:  '[[1,2],[3,[]]]' No error
released: [row a][released a][row b][released b] '[{"name":"a"},{"name":"b"}]' No error
made on the way: [brief a][brief a.1][brief a.2][brief a released][brief a.1 released][brief a.2 released][brief b][brief b.1][brief b.2][brief b released][brief b.1 released][brief b.2 released][brief last] '[[1,[2]],0,[1,[2]],null]' No error
[brief last released]of two classes: <2><[4]> '[1,2,3,[4],[[5],{"x":6},[[7]]]]' No error
as an object:  '{"0":{"0":1,"1":{"0":2}},"1":{},"2":{"0":{}}}' No error
deep:  '[[[[[[[[[[1]]]]]]]]]]' No error
deep, refused:  false Maximum stack depth exceeded
one array twice:  '[[1,2],[1,2],[[1,2],[[1,2]]]]' No error
keys that are no text:  '[{"":1},2]' Malformed UTF-8 characters, possibly incorrectly encoded
hooks: [hook]<"from a hook">[hook of a row]<3> '[1,{"plain":1,"name":"X","row":"from a hook"},2,{"name":"name"},3]' No error
enums:  '["Small","r","r"]' No error
bare enum:  false Non-backed enums have no default serialization
bare enum, partial: <2> '[1,0,2]' Non-backed enums have no default serialization
depth: <[[1]]> false Maximum stack depth exceeded
depth, partial: <[[1]]> '[[1],[[1]]]' Maximum stack depth exceeded
not a number: <1> false Inf and NaN cannot be JSON encoded
bytes:  false Malformed UTF-8 characters, possibly incorrectly encoded
bytes, thrown:  JsonException Malformed UTF-8 characters, possibly incorrectly encoded
#0 FILE(103): json_encode(Array, 4194304)
#1 FILE(140): show('bytes, thrown', Array, 4194304)
#2 {main}
Malformed UTF-8 characters, possibly incorrectly encoded
throws:  LogicException first
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(103): json_encode(Array)
#2 FILE(141): show('throws', Array)
#3 {main}
Inf and NaN cannot be JSON encoded
throws inside:  LogicException inner
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(23): json_encode(Object(Fails))
#2 [internal function]: Nested->jsonSerialize()
#3 FILE(103): json_encode(Array)
#4 FILE(142): show('throws inside', Array)
#5 {main}
No error
throws, flag:  LogicException first
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(103): json_encode(Array, 4194304)
#2 FILE(143): show('throws, flag', Array, 4194304)
#3 {main}
No error
throwing hook:  DomainException hook
#0 [internal function]: FailingHook->$a::get()
#1 FILE(103): json_encode(Array)
#2 FILE(144): show('throwing hook', Array)
#3 {main}
No error
throwing destructor:  RuntimeException destructor
#0 [internal function]: FailsLate->__destruct()
#1 FILE(103): json_encode(Array)
#2 FILE(145): show('throwing destru...', Array)
#3 {main}
No error
options to convert:  '[
    1
]' No error
unknown option:  TypeError json_encode(): Argument #2 ($flags) must be of type int, array given
#0 FILE(103): json_encode(Array, Array)
#1 FILE(147): show('unknown option', Array, Array)
#2 {main}
No error
recursion:  false Recursion detected
recursion of an array:  false Recursion detected
references:  '["referenced","referenced"]' No error
lazy: [initialized] '["lazy"]' No error
lazy proxy: [made] '[1,{"name":"proxied"},2]' No error
[released proxied]
["closure"]"called"1,2
rows:  '[1,"two",[3,null]]' No error
one row:  '1' No error
keys:  '{"a":1.5,"b":{"c":true}}' No error
order: <1><<3>[2,3]><3> '[1,[2,3],4]' No error
pretty:  '[
    {
        "a": []
    }
]' No error
itself:  '[{"shown":2},{"shown":2}]' No error
nested:  '[{"text":"1","inner":1},{"text":"{\\"text\\":\\"\\\\\\"x\\\\\\"\\",\\"inner\\":\\"x\\"}","inner":{"text":"\\"x\\"","inner":"x"}}]' No error
inside itself:  '[false,"Recursion detected"]' No error
generator:  '[{},1]' No error
by reference:  '[[1,2],[3,[]]]' No error
released: [row a][released a][row b][released b] '[{"name":"a"},{"name":"b"}]' No error
made on the way: [brief a][brief a.1][brief a.2][brief a released][brief a.1 released][brief a.2 released][brief b][brief b.1][brief b.2][brief b released][brief b.1 released][brief b.2 released][brief last] '[[1,[2]],0,[1,[2]],null]' No error
[brief last released]of two classes: <2><[4]> '[1,2,3,[4],[[5],{"x":6},[[7]]]]' No error
as an object:  '{"0":{"0":1,"1":{"0":2}},"1":{},"2":{"0":{}}}' No error
deep:  '[[[[[[[[[[1]]]]]]]]]]' No error
deep, refused:  false Maximum stack depth exceeded
one array twice:  '[[1,2],[1,2],[[1,2],[[1,2]]]]' No error
keys that are no text:  '[{"":1},2]' Malformed UTF-8 characters, possibly incorrectly encoded
hooks: [hook]<"from a hook">[hook of a row]<3> '[1,{"plain":1,"name":"X","row":"from a hook"},2,{"name":"name"},3]' No error
enums:  '["Small","r","r"]' No error
bare enum:  false Non-backed enums have no default serialization
bare enum, partial: <2> '[1,0,2]' Non-backed enums have no default serialization
depth: <[[1]]> false Maximum stack depth exceeded
depth, partial: <[[1]]> '[[1],[[1]]]' Maximum stack depth exceeded
not a number: <1> false Inf and NaN cannot be JSON encoded
bytes:  false Malformed UTF-8 characters, possibly incorrectly encoded
bytes, thrown:  JsonException Malformed UTF-8 characters, possibly incorrectly encoded
#0 FILE(103): json_encode(Array, 4194304)
#1 FILE(140): show('bytes, thrown', Array, 4194304)
#2 {main}
Malformed UTF-8 characters, possibly incorrectly encoded
throws:  LogicException first
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(103): json_encode(Array)
#2 FILE(141): show('throws', Array)
#3 {main}
Inf and NaN cannot be JSON encoded
throws inside:  LogicException inner
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(23): json_encode(Object(Fails))
#2 [internal function]: Nested->jsonSerialize()
#3 FILE(103): json_encode(Array)
#4 FILE(142): show('throws inside', Array)
#5 {main}
No error
throws, flag:  LogicException first
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(103): json_encode(Array, 4194304)
#2 FILE(143): show('throws, flag', Array, 4194304)
#3 {main}
No error
throwing hook:  DomainException hook
#0 [internal function]: FailingHook->$a::get()
#1 FILE(103): json_encode(Array)
#2 FILE(144): show('throwing hook', Array)
#3 {main}
No error
throwing destructor:  RuntimeException destructor
#0 [internal function]: FailsLate->__destruct()
#1 FILE(103): json_encode(Array)
#2 FILE(145): show('throwing destru...', Array)
#3 {main}
No error
options to convert:  '[
    1
]' No error
unknown option:  TypeError json_encode(): Argument #2 ($flags) must be of type int, array given
#0 FILE(103): json_encode(Array, Array)
#1 FILE(147): show('unknown option', Array, Array)
#2 {main}
No error
recursion:  false Recursion detected
recursion of an array:  false Recursion detected
references:  '["referenced","referenced"]' No error
lazy: [initialized] '["lazy"]' No error
lazy proxy: [made] '[1,{"name":"proxied"},2]' No error
[released proxied]
["closure"]"called"1,2
rows:  '[1,"two",[3,null]]' No error
one row:  '2' No error
keys:  '{"a":1.5,"b":{"c":true}}' No error
order: <1><<3>[2,3]><3> '[1,[2,3],4]' No error
pretty:  '[
    {
        "a": []
    }
]' No error
itself:  '[{"shown":2},{"shown":2}]' No error
nested:  '[{"text":"1","inner":1},{"text":"{\\"text\\":\\"\\\\\\"x\\\\\\"\\",\\"inner\\":\\"x\\"}","inner":{"text":"\\"x\\"","inner":"x"}}]' No error
inside itself:  '[false,"Recursion detected"]' No error
generator:  '[{},1]' No error
by reference:  '[[1,2],[3,[]]]' No error
released: [row a][released a][row b][released b] '[{"name":"a"},{"name":"b"}]' No error
made on the way: [brief a][brief a.1][brief a.2][brief a released][brief a.1 released][brief a.2 released][brief b][brief b.1][brief b.2][brief b released][brief b.1 released][brief b.2 released][brief last] '[[1,[2]],0,[1,[2]],null]' No error
[brief last released]of two classes: <2><[4]> '[1,2,3,[4],[[5],{"x":6},[[7]]]]' No error
as an object:  '{"0":{"0":1,"1":{"0":2}},"1":{},"2":{"0":{}}}' No error
deep:  '[[[[[[[[[[1]]]]]]]]]]' No error
deep, refused:  false Maximum stack depth exceeded
one array twice:  '[[1,2],[1,2],[[1,2],[[1,2]]]]' No error
keys that are no text:  '[{"":1},2]' Malformed UTF-8 characters, possibly incorrectly encoded
hooks: [hook]<"from a hook">[hook of a row]<3> '[1,{"plain":1,"name":"X","row":"from a hook"},2,{"name":"name"},3]' No error
enums:  '["Small","r","r"]' No error
bare enum:  false Non-backed enums have no default serialization
bare enum, partial: <2> '[1,0,2]' Non-backed enums have no default serialization
depth: <[[1]]> false Maximum stack depth exceeded
depth, partial: <[[1]]> '[[1],[[1]]]' Maximum stack depth exceeded
not a number: <1> false Inf and NaN cannot be JSON encoded
bytes:  false Malformed UTF-8 characters, possibly incorrectly encoded
bytes, thrown:  JsonException Malformed UTF-8 characters, possibly incorrectly encoded
#0 FILE(103): json_encode(Array, 4194304)
#1 FILE(140): show('bytes, thrown', Array, 4194304)
#2 {main}
Malformed UTF-8 characters, possibly incorrectly encoded
throws:  LogicException first
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(103): json_encode(Array)
#2 FILE(141): show('throws', Array)
#3 {main}
Inf and NaN cannot be JSON encoded
throws inside:  LogicException inner
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(23): json_encode(Object(Fails))
#2 [internal function]: Nested->jsonSerialize()
#3 FILE(103): json_encode(Array)
#4 FILE(142): show('throws inside', Array)
#5 {main}
No error
throws, flag:  LogicException first
#0 [internal function]: Fails->jsonSerialize()
#1 FILE(103): json_encode(Array, 4194304)
#2 FILE(143): show('throws, flag', Array, 4194304)
#3 {main}
No error
throwing hook:  DomainException hook
#0 [internal function]: FailingHook->$a::get()
#1 FILE(103): json_encode(Array)
#2 FILE(144): show('throwing hook', Array)
#3 {main}
No error
throwing destructor:  RuntimeException destructor
#0 [internal function]: FailsLate->__destruct()
#1 FILE(103): json_encode(Array)
#2 FILE(145): show('throwing destru...', Array)
#3 {main}
No error
options to convert:  '[
    1
]' No error
unknown option:  TypeError json_encode(): Argument #2 ($flags) must be of type int, array given
#0 FILE(103): json_encode(Array, Array)
#1 FILE(147): show('unknown option', Array, Array)
#2 {main}
No error
recursion:  false Recursion detected
recursion of an array:  false Recursion detected
references:  '["referenced","referenced"]' No error
lazy: [initialized] '["lazy"]' No error
lazy proxy: [made] '[1,{"name":"proxied"},2]' No error
[released proxied]
["closure"]"called"1,2
a list that changes:  '[0,1,2]' No error
after it:  '4' No error
an object that changes:  '{"a":1,"b":"old","c":"gone"}' No error
