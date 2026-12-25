--TEST--
ArrayAccess methods are called in PHP's order, with PHP's results and errors
--FILE--
<?php
// The ArrayAccess methods, entered for $object[$key], isset, unset and ??.
class Offsets implements ArrayAccess
{
    public function __construct(protected array $items = []) {}
    public function offsetExists(mixed $offset): bool { echo 'exists(', json_encode($offset), ') '; return isset($this->items[$offset]); }
    public function offsetGet(mixed $offset): mixed { echo 'get(', json_encode($offset), ') '; return $this->items[$offset] ?? null; }
    public function offsetSet(mixed $offset, mixed $value): void
    {
        echo 'set(', json_encode($offset), ') ';
        if ($offset === null) { $this->items[] = $value; } else { $this->items[$offset] = $value; }
    }
    public function offsetUnset(mixed $offset): void { echo 'unset(', json_encode($offset), ') '; unset($this->items[$offset]); }
}
class Typed extends Offsets
{
    public function offsetGet(mixed $offset): int { return $this->items[$offset]; }
    public function offsetSet($offset, $value): void { if ($value === 'refuse') { throw new LogicException("refused $offset"); } parent::offsetSet($offset, $value); }
}
class Stringable1 { public function __toString(): string { return 'text'; } }

set_error_handler(function (int $level, string $message) { echo "[$message] "; return true; });
function run(): void
{
    for ($round = 0; $round < 2; $round++) {
        $o = new Offsets(['a' => 1, 'zero' => 0, 'nested' => ['x' => 5], 'object' => new Offsets(['deep' => 7])]);
        echo $o['a'], "\n";
        echo $o[1.5] ?? 'fallback', "\n";
        echo $o['a'] ?? 'fallback', "\n";
        echo $o['nested']['x'], ' ', $o['nested']['y'] ?? 'none', "\n";
        echo $o['object']['deep'], "\n";
        var_dump(isset($o['a']), isset($o['missing']), isset($o['nested']['x']), empty($o['zero']), empty($o['missing']));
        $result = $o['b'] = 'value';
        echo $result, "\n";
        $o[] = 'appended';
        echo $o[0], "\n";
        $o['a'] += 4;
        $o['a']++;
        $o['a'] .= '!';
        echo $o['a'], "\n";
        $o['new'] ??= 'set once';
        $o['new'] ??= 'not again';
        echo $o['new'], "\n";
        unset($o['a'], $o['missing']);
        var_dump(isset($o['a']));
        $o['nested']['x'] = 6;
        echo $o['nested']['x'], "\n";
        $key = [1];
        echo json_encode($o[true]), json_encode($o[null]), "\n";
        $o[new Stringable1() . ''] = 1;
        echo "\n";
        $t = new Typed(['n' => 3, 'numeric' => '4', 'bad' => 'text']);
        echo $t['n'], $t['numeric'], "\n";
        try {
            echo $t['bad'];
        } catch (TypeError $error) {
            echo $error->getMessage(), "\n";
        }
        try {
            $t['k'] = 'refuse';
        } catch (LogicException $error) {
            echo $error->getMessage(), "\n";
        }
        ['first' => $first, 'k' => $second] = new Offsets(['first' => new Offsets([9]), 'k' => 8]);
        [0 => $inner] = $first;
        echo $inner, $second, "\n";
    }
}
run();
--EXPECT--
get("a") 1
exists(1.5) [Implicit conversion from float 1.5 to int loses precision] fallback
exists("a") get("a") 1
get("nested") 5 exists("nested") get("nested") none
get("object") get("deep") 7
exists("a") exists("missing") exists("nested") get("nested") exists("zero") get("zero") exists("missing") bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
set("b") value
set(null) get(0) appended
get("a") set("a") get("a") [Indirect modification of overloaded element of Offsets has no effect] get("a") set("a") get("a") 5!
exists("new") set("new") exists("new") get("new") get("new") set once
unset("a") unset("missing") exists("a") bool(false)
get("nested") [Indirect modification of overloaded element of Offsets has no effect] get("nested") 5
get(true) nullget(null) [Using null as an array offset is deprecated, use an empty string instead] null
set("text") 
34
Typed::offsetGet(): Return value must be of type int, string returned
refused k
get("first") get("k") get(0) 98
get("a") 1
exists(1.5) [Implicit conversion from float 1.5 to int loses precision] fallback
exists("a") get("a") 1
get("nested") 5 exists("nested") get("nested") none
get("object") get("deep") 7
exists("a") exists("missing") exists("nested") get("nested") exists("zero") get("zero") exists("missing") bool(true)
bool(false)
bool(true)
bool(true)
bool(true)
set("b") value
set(null) get(0) appended
get("a") set("a") get("a") [Indirect modification of overloaded element of Offsets has no effect] get("a") set("a") get("a") 5!
exists("new") set("new") exists("new") get("new") get("new") set once
unset("a") unset("missing") exists("a") bool(false)
get("nested") [Indirect modification of overloaded element of Offsets has no effect] get("nested") 5
get(true) nullget(null) [Using null as an array offset is deprecated, use an empty string instead] null
set("text") 
34
Typed::offsetGet(): Return value must be of type int, string returned
refused k
get("first") get("k") get(0) 98
