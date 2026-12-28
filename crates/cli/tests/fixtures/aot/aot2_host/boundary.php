<?php
// Hot calls across the compiled/interpreted boundary: arguments moved into
// calls, and receiver parameters that bridged instructions read unchanged.
class Rec {
    public function __construct(public array $data = ['k' => 'v']) {}
    public int $reads = 0;
    public function __get($k) {
        $this->reads++;
        if ($k === 'boom') { throw new RuntimeException("no $k"); }
        return $this->data[$k] ?? "no($k)";
    }
    // `func_get_args` keeps this one out of compiled code: calls to it from a
    // body cross into the interpreter and back on every round.
    public function sum() { $t = 0; foreach (func_get_args() as $x) { $t += $x; } return $t; }
}
function add3(int $a, int $b, int $c) { return $a + $b + $c; }
function hot(Rec $r, int $n) {
    $total = 0;
    for ($i = 0; $i < $n; $i++) {
        $total += add3($i, $n, $i);
        $total += $r->sum($i, $i + 1);
        $total += strlen($r->missing);
    }
    return $total . '/' . $r->reads;
}
$r = new Rec;
echo hot($r, 5), "\n";
echo hot(new Rec(['k' => 'w']), 3), "\n";
// An argument the callee receives by value keeps the caller's copy.
function collect() { $a = func_get_args(); $a[0][] = 'x'; return $a[0]; }
function pass(array $in) { return collect($in); }
$data = ['a', 'b'];
var_dump(pass($data));
var_dump($data);
// An exception crossing the boundary: its trace sees the compiled caller.
function thrower(Rec $r) { return $r->sum(1) + strlen($r->boom); }
try { echo thrower(new Rec), "\n"; } catch (Throwable $e) {
    echo get_class($e), ' ', $e->getMessage(), ' ', count($e->getTrace()), "\n";
}
// A by-reference argument makes the call decline into the interpreter whole.
function bump(&$x) { $x++; return $x; }
function refs(int $n) { $y = $n; $z = bump($y); return "$y/$z"; }
echo refs(4), "\n";

// A chain can reuse its accumulator only after separating shared storage.
function joined($base, $part, $n) {
    $copy = $base;
    $base .= $part;
    $base .= $n;
    return $copy . "|" . $base . "|" . $part . "|" . $n;
}
$shared = str_repeat('abc', 18);
echo joined($shared, $shared, PHP_INT_MIN), "\n", $shared, "\n";
echo bin2hex(joined("a\0", "é", 42)), "\n";
class FailingPart {
    public function __toString(): string { throw new Exception('part'); }
}
try {
    echo joined($shared, new FailingPart, 0);
} catch (Exception $e) {
    echo $e->getMessage(), " ", $shared, "\n";
}

// Borrowed native arguments can alias each other. On a type or encoding
// miss the ordinary call must see all inputs, including a wide integer.
function pieces($s, $offset) {
    $len = mb_strlen($s);
    $part = mb_substr($s, $offset, 1);
    return $part . ':' . $len . ':' . $s;
}
function duplicateInput($s) {
    str_repeat($s, 2);
    return str_starts_with($s, $s) && str_contains($s, 'd');
}
$text = str_repeat('abcdef', 4);
var_dump(pieces($text, 3), duplicateInput($text), $text);
var_dump(pieces("aéz", 1), pieces($text, PHP_INT_MAX));
try {
    pieces($text, []);
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
var_dump(pieces($text, -1), duplicateInput("a\0b"));

// A borrowed handler reads the current request encoding at every call.
$saved = mb_internal_encoding();
foreach (['UTF-8', 'ISO-8859-1', 'UTF-8'] as $encoding) {
    mb_internal_encoding($encoding);
    echo bin2hex(pieces("éA", 1)), "\n";
}
mb_internal_encoding($saved);

// A forward call must use the parent, an instance call the override.
class NativeClock extends DateTimeImmutable {
    public function format(string $fmt): string { return "override:" . $fmt; }
    public function raw($fmt) { return parent::format($fmt); }
    public function stamp() { return parent::getTimestamp(); }
}
function present($date, $pattern) { return $date->format($pattern); }
function timestampOf($date) { return $date->getTimestamp(); }
function inMap(WeakMap $map, $key) {
    return $map->offsetExists($key) ? $map->offsetGet($key) : false;
}
function missingKey(WeakMap $map, $key) { return $map->offsetGet($key); }
$plain = new DateTimeImmutable('@12345');
$clock = new NativeClock('@12345');
$pattern = str_repeat('Y-', 9) . 's';
var_dump(present($plain, $pattern), present($clock, $pattern), $clock->raw($pattern));
var_dump(timestampOf($plain), $clock->stamp(), $clock->raw('s'), $pattern);
try { $clock->raw([]); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
$map = new WeakMap;
$key = new stdClass;
var_dump(inMap($map, $key));
$map[$key] = ['first'];
$value = inMap($map, $key);
$value[] = 'copy';
var_dump(inMap($map, $key), $value);
unset($key);
var_dump(count($map));
try { missingKey($map, new stdClass); }
catch (Error $e) { echo get_class($e), ' via ', $e->getTrace()[1]['function'], "\n"; }

// What a property slot can hold besides a plain value.
class Slots
{
    public $wide = PHP_INT_MAX;
    public $list = [1, 2, 3];
    public $half = 0.5;
    public int $empty;
    public function pop() { return array_pop($this->list); }
    public function read()
    {
        $wide = $this->wide;
        $list = $this->list;
        return [$this->wide === $wide, $wide - 1, $this->wide > 5, count($this->list), $list, $this->half + $this->half];
    }
    public function none() { return $this->empty; }
}
function slots()
{
    $slots = new Slots;
    $slots->pop();
    echo json_encode($slots->read()), $slots->pop(), json_encode($slots->read());
    $alias = &$slots->half;
    $alias = 4;
    echo json_encode($slots->read()), "\n";
    try {
        $slots->none();
    } catch (Error $error) {
        echo $error->getMessage(), "\n";
    }
}
slots();
