--TEST--
Strings and array elements by key in hot loops: odd keys, references, warnings, magic and destructors
--FILE--
<?php
// Strings and array elements by key in hot loops: every function runs often
// enough to be compiled, and meets the unusual value only later.
const ROUNDS = 6000;

set_error_handler(function (int $level, string $message) { echo "[$level] $message\n"; return true; });

final class Text { public function __construct(private string $text) {} public function __toString(): string { return $this->text; } }
final class Bag implements ArrayAccess {
    public array $seen = [];
    public function offsetExists(mixed $o): bool { $this->seen[] = "has $o"; return $o !== 'none'; }
    public function offsetGet(mixed $o): mixed { $this->seen[] = "get $o"; return "bag-$o"; }
    public function offsetSet(mixed $o, mixed $v): void { $this->seen[] = "set " . ($o ?? 'null') . "=$v"; }
    public function offsetUnset(mixed $o): void { $this->seen[] = "unset $o"; }
}
final class Loud { public function __construct(public string $name) {} public function __destruct() { echo "gone {$this->name}\n"; } }

function same(array $values, mixed $wanted): string {
    $n = [0, 0, 0, 0, 0, 0];
    for ($i = 0; $i < ROUNDS; $i++) {
        $value = $values[$i % count($values)];
        if ($value === $wanted) { $n[0]++; }
        if ($value !== $wanted) { $n[1]++; }
        if ($value == $wanted) { $n[2]++; }
        if ($value != $wanted) { $n[3]++; }
        $n[4] += ($value === $wanted) ? 1 : 0;
        $n[5] += $value ? 1 : 0;
    }
    return implode(',', $n);
}
foreach ([['a', 'b', 'a'], ['10', '1e1', '010', ' 10', '10 '], ['', '0', 'false', null, false, 0], [1, 1.0, '1', true, 'one'],
    [[], [1], ['a' => 1], ['a' => '1']], ['abc', 'ABC', "abc\0"]] as $values) {
    foreach (['a', '10', '', null, false, 1, 'abc', [], ['a' => 1]] as $wanted) { echo same($values, $wanted), "\n"; }
}
function order(array $words): string {
    $n = 0; $m = 0; $o = 0;
    for ($i = 0; $i < ROUNDS; $i++) {
        $a = $words[$i % 5]; $b = $words[($i * 3 + 1) % 5];
        if ($a < $b) { $n++; }
        if ($a >= $b) { $m++; }
        $o += $a <=> $b;
    }
    return "$n $m $o";
}
echo order(['pear', 'apple', '9', '10', 'Pear']), "\n";

function read_keys(array $rows, array $names): string {
    $text = ''; $n = 0; $sum = 0;
    for ($i = 0; $i < ROUNDS; $i++) {
        $row = $rows[$i % count($rows)];
        $name = $names[$i % count($names)];
        $sum += $row['n'];
        $n += isset($row[$name]) ? 1 : 0;
        $n += empty($row[$name]) ? 0 : 10;
        $last = $row[$name] ?? 'none';
        $deep = $row['deep'][$name] ?? 'nothing';
        $deeper = $row['deep']['x']['y'] ?? null;
        if ($deeper !== null) { $n += 100; }
        if ($i > ROUNDS - 9) { $text .= "$last/$deep;"; }
    }
    return "$sum $n $text";
}
$inner = 'shared';
echo read_keys([
    ['n' => 1, 'name' => 'first', '7' => 'seven', 'deep' => ['name' => 'x', 'x' => ['y' => 1]]],
    ['n' => 2, 'name' => null, 'deep' => null], ['n' => 3, 'name' => '', 'ref' => &$inner, 'deep' => ['x' => null]],
    ['n' => 4, 7 => [], 'deep' => 'text'],
], ['name', '7', 'ref', '07', 7, true, false]), "\n";

function missing(array $row, string $key, int $at): int {
    $n = 0;
    for ($i = 0; $i < ROUNDS; $i++) {
        if ($i === $at) { $key = 'missing'; }
        $value = $row[$key];
        if ($value === null) { $n++; }
        if ($i === $at) { $key = 'a'; }
    }
    return $n;
}
echo missing(['a' => 1], 'a', ROUNDS - 3), "\n";
function odd_keys(array $row, array $keys): string {
    $text = '';
    for ($i = 0; $i < ROUNDS; $i++) {
        $key = $i > ROUNDS - 7 ? $keys[$i % 6] : 'a';
        $value = $row[$key] ?? 'none';
        if ($i > ROUNDS - 7) { $text .= $value . ','; }
    }
    return $text;
}
echo odd_keys(['a' => 'A', '' => 'empty', 1 => 'one', 0 => 'zero'], [null, 1.5, true, false, '1', '01']), "\n";
function objects(array $list): string {
    $n = 0; $text = '';
    for ($i = 0; $i < ROUNDS; $i++) {
        $one = $list[$i > ROUNDS - 4 ? $i % 3 : 0];
        if ($one['a'] === 'bag-a') { $n++; }
        if (isset($one['none'])) { $n += 10; }
        $text = 'x' . ($one['b'] ?? 'no') . 'y';
    }
    return "$n $text";
}
$bag = new Bag;
echo objects([['a' => 'bag-a', 'b' => 'q'], $bag, ['a' => new Text('bag-a')]]), ' ', implode('|', $bag->seen), "\n";

function build(int $rounds): array {
    $a = ['x' => 1]; $copy = null; $b = null; $r = ['k' => 'before']; $held = &$r['k'];
    for ($i = 0; $i < $rounds; $i++) {
        if ($i === $rounds - 2) { $copy = $a; }
        $a['x'] = $i;
        $a['s' . ($i % 5)] = 'v' . $i;
        $a['in']['side' . ($i % 3)] = $i;
        $a['in']['deep'] = ['l' => $i, 'm' => 'M', 5 => null, '5' => 'five'];
        $b['new'] = $i; $b['7'] = 'seven'; $b[7] = $i;
        $r['k'] = "after $i";
    }
    return [$a, $copy, $b, $r, $held];
}
echo json_encode(build(ROUNDS)), "\n";
function scalar_base(int $rounds): void {
    $a = [];
    for ($i = 0; $i < $rounds; $i++) {
        if ($i === $rounds - 1) { $a = 5; }
        try { $a['x'] = $i; } catch (Error $e) { echo get_class($e), $e->getMessage(), "\n"; }
    }
    var_dump($a);
}
scalar_base(ROUNDS);
function string_base(int $rounds): void {
    $a = ['x' => 'abc'];
    for ($i = 0; $i < $rounds; $i++) {
        if ($i === $rounds - 2) { $a = 'text'; }
        $has = isset($a['x']) ? 1 : 0; $got = $a['x'] ?? 'none';
    }
    echo $has, $got, "\n";
}
string_base(ROUNDS);

function join_up(int $rounds, mixed $odd): string {
    $text = ''; $keep = 'start'; $n = 0; $line = '';
    for ($i = 0; $i < $rounds; $i++) {
        $value = $i === $rounds - 1 ? $odd : $i;
        $line = 'a' . $value . 'b' . -$i . "c{$keep}d";
        $keep = $line; $line = $line . '!'; $twice = $line . $line;
        if (strlen($keep) > 40) { $keep = 's' . ($i % 10); }
        $n += strlen($line) + strlen($twice);
        $s = (string) $value; $t = (string) null . (string) true;
        if ($s === '17') { $n++; }
    }
    return "$n $line $keep $s$t";
}
foreach ([5, 1.5, null, true, 'str', new Text('txt')] as $odd) { echo join_up(ROUNDS, $odd), "\n"; }
try { echo join_up(ROUNDS, [1]), "\n"; } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
try { echo join_up(ROUNDS, new Bag), "\n"; } catch (Throwable $e) { echo $e->getMessage(), "\n"; }

abstract class Repository {
    protected array $items = ['app' => ['name' => 'demo', 'none' => null], 'list' => ['a', 'b']];
    private array $own = ['p' => 1];
    public ?array $maybe = null;
    public array $unset;
    public function own(string $k): mixed { return $this->own[$k] ?? 'no own'; }
    public function has(string $k): bool { return isset($this->items[$k]); }
}
#[AllowDynamicProperties]
final class Config extends Repository {
    private array $own = ['p' => 2];
    public readonly array $fixed;
    public string $text = 'text';
    public ?Config $next = null;
    public function __construct() { $this->fixed = ['f' => 'F']; }
    public function get(string $group, string|int $key, mixed $default = null): mixed { return $this->items[$group][$key] ?? $default; }
    public function mine(string $k): mixed { return $this->own[$k] ?? 'none'; }
    public function plain(string $g, string $k): mixed { return $this->items[$g][$k]; }
    public function set(string $g, string $k, mixed $v): void { $this->items[$g][$k] = $v; }
    public function put(string $k, mixed $v): mixed { $this->maybe[$k] = $v; return $this->maybe[$k]; }
    public function all(): array { return $this->items; }
    public function freeze(): void { $this->fixed['f'] = 'G'; }
    public function unset(string $k): mixed { return $this->unset[$k] ?? 'unset'; }
    public function fill(string $k): mixed { $this->unset[$k] = 1; return $this->unset; }
    public function away(): void { unset($this->text); }
}
function config(int $rounds): string {
    $c = new Config; $n = 0; $before = $c->all(); $rows = ['x' => $c, 'y' => ['z' => $c], 'n' => null];
    for ($i = 0; $i < $rounds; $i++) {
        $n += strlen($c->get('app', 'name', 'none')) + strlen($c->get('app', 'none', 'none')) + strlen($c->get('list', 1, 'xx')) + strlen($c->get('gone', 'x', 'four'));
        $n += $c->has('app') ? 1 : 0; $n += $c->has('nope') ? 1 : 0;
        $n += $c->mine('p') + $c->own('p');
        $c->set('app', 'k' . ($i % 3), $i); $c->set('new', 'k', $i);
        $n += $c->put('q', 2);
        $n += strlen($rows['x']->text) + strlen($rows['y']['z']->text) + strlen($rows['n']->text ?? 'nil') + strlen($rows['none']->text ?? 'n');
        $n += strlen($c->unset('a'));
        $n += $c->next->next->text ?? 1;
    }
    try { $c->freeze(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
    echo $c->plain('app', 'absent') ?? 'NULL', "\n"; var_dump($c->plain('absent', 'absent'));
    echo json_encode([$before, $c->all(), $c->fill('z'), $c->unset('z')]), "\n";
    $c->away(); echo $rows['x']->text ?? 'was unset', "\n"; try { echo $rows['x']->text; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    return (string) $n;
}
echo config(ROUNDS), "\n";

function releases(int $rounds): void {
    $a = ['k' => 0]; $b = ['in' => ['k' => 0]];
    for ($i = 0; $i < $rounds; $i++) {
        $value = $i % 2000 === 7 ? new Loud("v$i") : $i;
        $a['k'] = $value; $b['in']['k'] = $value; $kind = is_object($a['k']) ? 'object' : 'number';
        $value = null;
        if ($i % 2000 < 10 && $i % 2000 > 5) { echo $i, $kind, "\n"; }
    }
}
releases(ROUNDS);
function natives(array $words, int $rounds): string {
    $n = 0; $kinds = [];
    for ($i = 0; $i < $rounds; $i++) {
        $word = $words[$i % count($words)];
        if (str_starts_with($word, 'ro')) { $n++; }
        if (str_contains($word, 'u')) { $n += 10; }
        if (in_array($word, ['route', 'x', '10'], true)) { $n += 100; }
        if (in_array($word, ['1e1', 'y'])) { $n += 1000; }
        if (array_key_exists($word, ['route' => 1, 10 => null])) { $n += 10000; }
        $n += strlen(strtolower($word)) + count([$word, 'k' => $i, $word => 2]);
        $kinds[gettype($word)] = is_string($word) ? 's' : 'o';
    }
    return $n . json_encode($kinds);
}
echo natives(['route', 'Rolf', '10', 'q'], ROUNDS), "\n";
try { echo natives(['route', 5, null, 1.5], 40), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
function undefined_use(int $rounds): int {
    $n = 0;
    for ($i = 0; $i < $rounds; $i++) {
        if ($i < $rounds - 1) { $x = 'a'; } else { unset($x); }
        if (($x ?? 'none') === 'a') { $n++; }
        if ($i === $rounds - 1 && $x === 'a') { $n++; }
        if ($i === $rounds - 1) { $y = 'p' . $x; $n += strlen($y); }
    }
    return $n;
}
echo undefined_use(ROUNDS), "\n";
function tally(int $rounds): string {
    $n = ['a' => 0, 'f' => 0.5, '7' => PHP_INT_MAX - 2, 's' => 'text']; $held = &$n['f']; $copy = null; $seen = 0;
    for ($i = 0; $i < $rounds; $i++) {
        if ($i === $rounds - 3) { $copy = $n; }
        $key = $i === $rounds - 1 ? 'new' : 'a';
        $n[$key] += 2; $n['a'] += 0.5; $n['f'] += 1;
        if ($i > $rounds - 5) { $n['7'] += 1; }
        $n['t' . ($i % 4)] = $i;
        unset($n['t' . ($i % 3)], $n['never'], $n['b' . $i]);
        $seen += count($n);
        if ($i % 2000 === 9) { $n['x'] = new Loud("x$i"); unset($n['x']); echo "unset $i\n"; }
    }
    return json_encode([$n, $copy, $seen]);
}
echo tally(ROUNDS), "\n";
--EXPECT--
4000,2000,4000,2000,4000,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
1200,4800,6000,0,1200,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,1000
0,6000,0,6000,0,1000
1000,5000,3000,3000,1000,1000
1000,5000,4000,2000,1000,1000
1000,5000,5000,1000,1000,1000
0,6000,0,6000,0,1000
0,6000,0,6000,0,1000
0,6000,2000,4000,0,1000
0,6000,0,6000,0,1000
0,6000,1200,4800,0,6000
0,6000,1200,4800,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
1200,4800,4800,1200,1200,6000
0,6000,1200,4800,0,6000
0,6000,0,6000,0,6000
0,6000,1200,4800,0,6000
0,6000,0,6000,0,4500
0,6000,0,6000,0,4500
0,6000,0,6000,0,4500
0,6000,1500,4500,0,4500
0,6000,1500,4500,0,4500
0,6000,0,6000,0,4500
0,6000,0,6000,0,4500
1500,4500,1500,4500,1500,4500
1500,4500,3000,3000,1500,4500
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
2000,4000,2000,4000,2000,6000
0,6000,0,6000,0,6000
0,6000,0,6000,0,6000
1200 4800 2400
15000 160091 first/x;none/nothing;shared/nothing;none/nothing;seven/nothing;none/nothing;none/nothing;none/nothing;
[2] Undefined array key "missing"
1
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
empty,one,one,zero,one,none,
5999 xnoy get a|has none|has b|get b
[{"x":5999,"s0":"v5995","in":{"side0":5997,"deep":{"l":5999,"m":"M","5":"five"},"side1":5998,"side2":5999},"s1":"v5996","s2":"v5997","s3":"v5998","s4":"v5999"},{"x":5997,"s0":"v5995","in":{"side0":5997,"deep":{"l":5997,"m":"M","5":"five"},"side1":5995,"side2":5996},"s1":"v5996","s2":"v5997","s3":"v5993","s4":"v5994"},{"new":5999,"7":5999},{"k":"after 5999"},"after 5999"]
ErrorCannot use a scalar value as an array
int(5)
0none
526348 a5b-5999ca5998b-5998ca5997b-5997cs6ddd! a5b-5999ca5998b-5998ca5997b-5997cs6ddd 51
526354 a1.5b-5999ca5998b-5998ca5997b-5997cs6ddd! a1.5b-5999ca5998b-5998ca5997b-5997cs6ddd 1.51
526345 ab-5999ca5998b-5998ca5997b-5997cs6ddd! ab-5999ca5998b-5998ca5997b-5997cs6ddd 1
526348 a1b-5999ca5998b-5998ca5997b-5997cs6ddd! a1b-5999ca5998b-5998ca5997b-5997cs6ddd 11
526354 astrb-5999ca5998b-5998ca5997b-5997cs6ddd! astrb-5999ca5998b-5998ca5997b-5997cs6ddd str1
526354 atxtb-5999ca5998b-5998ca5997b-5997cs6ddd! atxtb-5999ca5998b-5998ca5997b-5997cs6ddd txt1
[2] Array to string conversion
[2] Array to string conversion
526360 aArrayb-5999ca5998b-5998ca5997b-5997cs6ddd! s9 Array1
Object of class Bag could not be converted to string
Cannot indirectly modify readonly property Config::$fixed
[2] Undefined array key "absent"
NULL
[2] Undefined array key "absent"
[2] Trying to access array offset on null
NULL
[{"app":{"name":"demo","none":null},"list":["a","b"]},{"app":{"name":"demo","none":null,"k0":5997,"k1":5998,"k2":5999},"list":["a","b"],"new":{"k":5999}},{"z":1},1]
was unset
Typed property Config::$text must not be accessed before initialization
222000
6number
7object
gone v7
8number
9number
2006number
2007object
gone v2007
2008number
2009number
4006number
4007object
gone v4007
4008number
4009number
31852500{"string":"s"}
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] str_starts_with(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] str_contains(): Passing null to parameter #1 ($haystack) of type string is deprecated
[8192] Using null as the key parameter for array_key_exists() is deprecated, use an empty string instead
[8192] strtolower(): Passing null to parameter #1 ($string) of type string is deprecated
[8192] Using null as an array offset is deprecated, use an empty string instead
[8192] Implicit conversion from float 1.5 to int loses precision
[8192] Implicit conversion from float 1.5 to int loses precision
101320{"string":"s","integer":"o","NULL":"o","double":"o"}
[2] Undefined variable $x
[2] Undefined variable $x
6000
gone x9
unset 9
gone x2009
unset 2009
gone x4009
unset 4009
[2] Undefined array key "new"
[{"a":14998,"f":6000.5,"7":9.223372036854776e+18,"s":"text","t3":5999,"new":2},{"a":14992.5,"f":6000.5,"7":9223372036854775806,"s":"text","t3":5995,"t0":5996},34498]
