--TEST--
Wide int boundaries with scalar arithmetic, branches, references, COW and a re-entered destructor
--FILE--
<?php
// Integers around the 48-bit boundary of the value word, scalar
// arithmetic and branches over them, reference aliases, copy-on-write,
// and a destructor that re-aliases itself once.

$edge47 = 140737488355327;   // 2^47 - 1, the largest int kept in a word
$wide = 140737488355328;     // 2^47, the first int past it
$edge48 = 281474976710655;   // 2^48 - 1

var_dump($edge47, $wide, $edge48, $wide << 1, $edge48 + 1);
var_dump($wide - 1, $wide + 1, $edge48 * 2, intdiv($edge48, $wide), $edge48 % 1000);
var_dump($wide >> 40, $wide & 0xFF, ~$wide, $wide + 0.5, $edge48 / 2);

foreach ([$edge47, $wide, $edge48, $wide * 2] as $n) {
    if ($n < $wide) {
        echo "below: $n\n";
    } elseif ($n === $wide) {
        echo "at: $n\n";
    } else {
        echo "above: $n\n";
    }
}
echo $edge47 < $wide ? "lt\n" : "ge\n";
var_dump($wide === 140737488355328, $wide == 140737488355328.0, $wide <=> $edge48);

$sum = $edge47;
for ($i = 0; $i < 3; $i++) {
    $sum++;
}
var_dump($sum, $sum - $wide);

$a = $wide;
$b = &$a;
$b = $edge48;
var_dump($a, $b);
$c = &$b;
$c++;
var_dump($a, $c);
unset($b);
$c = 1;
var_dump($a, $c);

$packed = [$edge47, 'tag' => $wide];
$copy = $packed;
$copy[] = $edge48;
$copy['tag'] = 0;
var_dump($packed, $copy);
$text = 'wide';
$alias = $text;
$alias .= '-int';
var_dump($text, $alias);

final class Reentry
{
    public static ?Reentry $kept = null;

    public function __construct(public int $tag) {}

    public function __destruct()
    {
        echo "~{$this->tag}\n";
        self::$kept = $this;
    }
}

$r = new Reentry($wide);
unset($r);
echo "after unset\n";
Reentry::$kept = null;
echo "end\n";
--EXPECT--
int(140737488355327)
int(140737488355328)
int(281474976710655)
int(281474976710656)
int(281474976710656)
int(140737488355327)
int(140737488355329)
int(562949953421310)
int(1)
int(655)
int(128)
int(0)
int(-140737488355329)
float(140737488355328.5)
float(140737488355327.5)
below: 140737488355327
at: 140737488355328
above: 281474976710655
above: 281474976710656
lt
bool(true)
bool(true)
int(-1)
int(140737488355330)
int(2)
int(281474976710655)
int(281474976710655)
int(281474976710656)
int(281474976710656)
int(1)
int(1)
array(2) {
  [0]=>
  int(140737488355327)
  ["tag"]=>
  int(140737488355328)
}
array(3) {
  [0]=>
  int(140737488355327)
  ["tag"]=>
  int(0)
  [1]=>
  int(281474976710655)
}
string(4) "wide"
string(8) "wide-int"
~140737488355328
after unset
end
