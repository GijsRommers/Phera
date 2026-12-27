--TEST--
Literals run together with the instruction that reads them: warnings, references, magic, destructors, catch
--FILE--
<?php
// Literals next to the instruction that reads them, in every way that can go wrong.
class Told { public function __construct(private string $n) {} public function __destruct() { echo "gone {$this->n}\n"; } public function __toString(): string { echo "asked {$this->n}\n"; return "<{$this->n}>"; } }
class Box implements ArrayAccess {
    public function offsetExists(mixed $o): bool { echo "has $o\n"; return $o !== 'none'; }
    public function offsetGet(mixed $o): mixed { echo "get $o\n"; return "box $o"; }
    public function offsetSet(mixed $o, mixed $v): void { echo "set\n"; }
    public function offsetUnset(mixed $o): void {}
}
set_error_handler(function (int $no, string $text, string $file, int $line) { echo "[$line] $text\n"; return true; });

function reads(mixed $base, int $round): void {
    if ($round > 2) return;
    var_dump($base['name']);
    var_dump($base['name'] ?? 'other');
    var_dump(isset($base['name']), empty($base['name']));
    if (isset($base['name'])) { echo "there\n"; } else { echo "not there\n"; }
    var_dump(isset($base['7']), $base['7'] ?? null);
}
foreach ([['name' => 'n', '7' => 'seven'], ['name' => null], [], null, 5, new Box, new ArrayObject(['name' => 3])] as $base) { reads($base, 1); }
try { reads('text', 1); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), "\n"; }

function referenced(): void {
    $row = ['name' => 'a', 'n' => 1]; $alias = &$row; $inner = &$row['name'];
    echo $alias['name'], $row['name'], $row['n'] === 1 ? 'one' : 'other', "\n";
    $inner = 'b'; echo $alias['name'] === 'b' ? 'yes' : 'no', $row['name'] . '!', '!' . $alias['name'], "\n";
    $text = 'x'; $also = &$text; $text = 'y'; echo $also, $also === 'y' ? '=' : '#', "\n";
    $also .= 'z'; $text .= ''; echo $text, "\n"; $text = 1.5; $also *= 2.5; var_dump($text);
}
referenced();

function compared(mixed $v): string {
    $out = '';
    if ($v === 'abc') $out .= 'a'; if ('abc' === $v) $out .= 'b'; if ($v !== 'abc') $out .= 'c';
    if ($v == 'abc') $out .= 'd'; if ($v == '1') $out .= 'e'; if ('1e0' == $v) $out .= 'f'; if ($v != '') $out .= 'g';
    if ($v < 'b') $out .= 'h'; if ('b' < $v) $out .= 'i'; if ($v === 1.5) $out .= 'j'; if ($v <= 1.5) $out .= 'k'; if ($v === ['q']) $out .= 'l';
    return $out . (($v === 'abc') ? '1' : '0') . ($v <=> 'abc');
}
foreach (['abc', 'ab' . chr(99), str_repeat('abc', 1), '', '1', '1.0', 'b', 1, 0, 1.5, -0.0, null, true, false, ['q'], [], '0'] as $v) { echo compared($v), "\n"; }
echo compared(new Told('cmp')), "\n";
echo compared(NAN), "\n";

function texts(mixed $v, int $n): void {
    $s = ''; for ($i = 0; $i < $n; $i++) { $s .= 'ab'; $s .= '-'; $s = $s . '+'; $s = '(' . $s; }
    echo $s, '|', $v . 'x', '|', 'x' . $v, "\n"; $t = $s; $t .= '!'; echo $s === $t ? 'same' : 'apart', "\n";
    $u = $v; $u .= 'end'; var_dump($u);
}
foreach (['s', 5, 1.0, 1e25, null, true] as $v) { texts($v, 2); }
texts(new Told('text'), 1);
try { texts([], 1); } catch (Throwable $e) { echo get_class($e), "\n"; }
try { $a = [1]; $a .= 'x'; var_dump($a); $o = new Told('add'); $o += 1.5; } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
unset($o);

function numbers(): void {
    $x = 3; $x = $x * 0.5; $x += 1.25; $x = 2.0 - $x; $x /= 0.5; var_dump($x); $big = PHP_INT_MAX; $big += 9223372036854775807; var_dump($big);
    $s = '5'; $s += 1.5; var_dump($s); $s = 'abc'; try { $s *= 1.5; } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
    $a = ['k' => 1]; $a += ['k' => 2, 'l' => 3]; echo json_encode($a), "\n"; $m = '5 apples'; $m += 1.5; var_dump($m);
    try { echo 1.5 % 0.5; } catch (Throwable $e) { echo $e->getMessage(), "\n"; }
}
numbers();

function overwritten(): void {
    $o = new Told('one'); echo "before\n"; $o = 'text'; echo "after $o\n"; $o = [new Told('two')]; $o = 'more'; echo "end\n";
    $k = $undefined . 'lit'; echo $k, "\n"; if ($missing === 'x') { echo "never\n"; } echo $nothing['name'] ?? 'default', "\n";
}
overwritten();

function loops(): string {
    $words = ['a', 'b', 'stop', 'c']; $i = 0; $seen = '';
    do { $w = $words[$i++]; $seen .= $w; $seen .= ','; } while ($w !== 'stop');
    while (($w = $words[$i % 4]) !== 'b') { $i++; $seen .= $w === 'a' ? 'A' : '.'; }
    foreach (['x' => 'one', 'y' => 'two', 'z' => 'three'] as $k => $v) { $seen .= match ($v) { 'one' => '1', 'two' => '2', default => $k }; switch ($k) { case 'x': $seen .= 'X'; break; case 'y': $seen .= 'Y'; default: $seen .= '*'; } }
    return $seen;
}
echo loops(), "\n";

function given(): Generator { $kind = 'first'; while ($kind !== 'last') { $got = yield $kind . ':'; $kind = $got['kind'] ?? 'last'; } return $kind . '.'; }
$g = given(); echo $g->current(); echo $g->send(['kind' => 'second']); $g->send([]); echo $g->getReturn(), "\n";

function caught(array $row): string {
    set_error_handler(function ($n, $m) { throw new ErrorException($m); });
    try { $r = 'got ' . $row['missing']; } catch (ErrorException $e) { $r = $e->getMessage() . '@' . $e->getLine(); } finally { restore_error_handler(); }
    return $r . '/' . ($row['kind'] === 'k' ? 'kept' : 'lost');
}
echo caught(['kind' => 'k']), "\n", caught(['kind' => 'k', 'missing' => 1]), "\n";
echo (['a' => 'direct'])['a'], ['p', 'q'][1], 'text'['0'], "\n";
const ROWS = ['one' => ['two' => 'three']]; echo ROWS['one']['two'], ROWS['one']['four'] ?? 'four', "\n";
$global = 'g'; function writes(): void { global $global; $global = 'changed'; $GLOBALS['made'] = 'made'; } writes(); echo $global, $made === 'made' ? '!' : '?', "\n";
echo "done\n";
--EXPECT--
string(1) "n"
string(1) "n"
bool(true)
bool(false)
there
bool(true)
string(5) "seven"
NULL
string(5) "other"
bool(false)
bool(true)
not there
bool(false)
NULL
[14] Undefined array key "name"
NULL
string(5) "other"
bool(false)
bool(true)
not there
bool(false)
NULL
[14] Trying to access array offset on null
NULL
string(5) "other"
bool(false)
bool(true)
not there
bool(false)
NULL
[14] Trying to access array offset on int
NULL
string(5) "other"
bool(false)
bool(true)
not there
bool(false)
NULL
get name
string(8) "box name"
has name
get name
string(8) "box name"
has name
has name
get name
bool(true)
bool(false)
has name
there
has 7
has 7
get 7
bool(true)
string(5) "box 7"
int(3)
int(3)
bool(true)
bool(false)
there
bool(false)
NULL
TypeError: Cannot access offset of type string on string 14
aaone
yesb!!b
y=
yz
float(3.75)
abdgh10
abdgh10
abdgh10
chk0-1
cefghk0-1
cefghk0-1
cg01
cefghk0-1
cghk0-1
cghjk0-1
cghk0-1
chk0-1
cdefgk00
chk0-1
cgil01
cgi01
cghk0-1
asked cmp
asked cmp
asked cmp
asked cmp
asked cmp
asked cmp
[36] Object of class Told could not be converted to float
asked cmp
gone cmp
cghk0-1
cg01
((ab-+ab-+|sx|xs
apart
string(4) "send"
((ab-+ab-+|5x|x5
apart
string(4) "5end"
((ab-+ab-+|1x|x1
apart
string(4) "1end"
((ab-+ab-+|1.0E+25x|x1.0E+25
apart
string(10) "1.0E+25end"
((ab-+ab-+|x|x
apart
string(3) "end"
((ab-+ab-+|1x|x1
apart
string(4) "1end"
(ab-+|asked text
<text>x|asked text
x<text>
apart
asked text
string(9) "<text>end"
gone text
(ab-+|[45] Array to string conversion
Arrayx|[45] Array to string conversion
xArray
apart
[46] Array to string conversion
string(8) "Arrayend"
[51] Array to string conversion
string(6) "Arrayx"
TypeError: Unsupported operand types: Told + float
gone add
float(-1.5)
float(1.8446744073709552E+19)
float(6.5)
Unsupported operand types: string * float
{"k":1,"l":3}
[57] A non-numeric value encountered
float(6.5)
[58] Implicit conversion from float 1.5 to int loses precision
[58] Implicit conversion from float 0.5 to int loses precision
Modulo by zero
before
gone one
after text
gone two
end
[64] Undefined variable $undefined
lit
[64] Undefined variable $missing
default
a,b,stop,.A1X2Y*z*
first:second:last.
Undefined array key "missing"@81/kept
got 1/kept
directqt
threefour
changed!
done
