--TEST--
preg_match replaces $matches in its old array, run-time patterns repeat, appends stay inline, unused reads in try do not warn
--FILE--
<?php
// $matches is replaced on every call, also when it reuses the old array.
$found = [];
foreach (['a1', 'b', 'c22', '', 'd333'] as $subject) {
    $hit = preg_match('/([a-z])(\d+)?/', $subject, $m);
    $found[] = [$hit, $m];
}
var_export($found);
echo "\n";
// A copy of $matches keeps the old match.
preg_match('/(\w+)/', 'first', $m);
$copy = $m;
preg_match('/(\w+)/', 'second', $m);
var_export([$copy, $m]);
echo "\n";
// $matches as a reference into an array, and as an array element.
$holder = ['m' => null];
$alias = &$holder['m'];
preg_match('/x(y)/', 'xy', $alias);
preg_match('/x(z)/', 'xy', $holder['m']);
var_export($holder);
echo "\n";
// The old value is released when the new one is stored.
class Noisy { function __construct(public $name) {} function __destruct() { echo "drop {$this->name}\n"; } }
$m = [new Noisy('old')];
echo "before\n";
preg_match('/q/', 'none', $m);
echo "after\n";
$m = [new Noisy('kept')];
$keep = $m;
preg_match('/(r)/', 'r', $m);
echo "stored\n";
unset($keep);
echo "released\n";
// Patterns built at run time, again and again, under changing limits.
$parts = ['ab', 'a+b', '(a)(b)?', 'ab'];
foreach ([0, 1, 2] as $round) {
    foreach ($parts as $part) {
        $pattern = '/^' . $part . '$/';
        echo $round, ' ', $pattern, ' ', preg_match($pattern, 'ab', $mm), ' ', implode(',', $mm), "\n";
    }
    ini_set('pcre.backtrack_limit', $round === 1 ? '2' : '1000000');
    var_dump(preg_match('/^' . '(a+)+$' . '/', 'aaaaaaaaaaaa!'), preg_last_error_msg());
    ini_restore('pcre.backtrack_limit');
}
// Appending in place keeps copies apart, inline and beyond.
$text = 'ab';
$shared = $text;
$text .= 'c';
$text .= 12;
$text .= -3;
$other = $text;
for ($i = 0; $i < 12; $i++) {
    $text .= "x$i";
}
$text .= 'y';
var_dump($shared, $other, $text, strlen($text));
$built = '';
foreach (range(1, 30) as $n) { $built .= $n; $snap[$n] = $built; }
var_dump($snap[3], $snap[17], $built);
// An unused read of a variable, inside and outside try, warns in neither.
function plain() { $x; echo "plain\n"; }
function guarded() { try { $y; echo "guarded\n"; } catch (Exception $e) {} }
function appended($s) { try { $s .= '!'; } catch (Error $e) {} return $s; }
plain();
guarded();
var_dump(appended('hey'));
--EXPECT--
array (
  0 => 
  array (
    0 => 1,
    1 => 
    array (
      0 => 'a1',
      1 => 'a',
      2 => '1',
    ),
  ),
  1 => 
  array (
    0 => 1,
    1 => 
    array (
      0 => 'b',
      1 => 'b',
    ),
  ),
  2 => 
  array (
    0 => 1,
    1 => 
    array (
      0 => 'c22',
      1 => 'c',
      2 => '22',
    ),
  ),
  3 => 
  array (
    0 => 0,
    1 => 
    array (
    ),
  ),
  4 => 
  array (
    0 => 1,
    1 => 
    array (
      0 => 'd333',
      1 => 'd',
      2 => '333',
    ),
  ),
)
array (
  0 => 
  array (
    0 => 'first',
    1 => 'first',
  ),
  1 => 
  array (
    0 => 'second',
    1 => 'second',
  ),
)
array (
  'm' => 
  array (
  ),
)
before
drop old
after
stored
drop kept
released
0 /^ab$/ 1 ab
0 /^a+b$/ 1 ab
0 /^(a)(b)?$/ 1 ab,a,b
0 /^ab$/ 1 ab
int(0)
string(8) "No error"
1 /^ab$/ 1 ab
1 /^a+b$/ 1 ab
1 /^(a)(b)?$/ 1 ab,a,b
1 /^ab$/ 1 ab
bool(false)
string(25) "Backtrack limit exhausted"
2 /^ab$/ 1 ab
2 /^a+b$/ 1 ab
2 /^(a)(b)?$/ 1 ab,a,b
2 /^ab$/ 1 ab
int(0)
string(8) "No error"
string(2) "ab"
string(7) "abc12-3"
string(34) "abc12-3x0x1x2x3x4x5x6x7x8x9x10x11y"
int(34)
string(3) "123"
string(25) "1234567891011121314151617"
string(51) "123456789101112131415161718192021222324252627282930"
plain
guarded
string(4) "hey!"
