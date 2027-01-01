<?php
declare(strict_types=1);

function swapped($a, $b) { return sub2($b, $a); }
function duplicated($a) { return sub2($a, $a); }
function literal($a) { return sub2(17, $a); }

try { swapped(2, 9); }
catch (Error $e) { echo $e->getMessage(), "\n"; }
require __DIR__ . '/math.php';
echo swapped(2, 9), ' ', duplicated(4), ' ', literal(2), "\n";
foreach (['2', PHP_INT_MIN] as $n) {
    try { echo swapped($n, 1); }
    catch (TypeError $e) {
        echo $e->getMessage(), ' ', $e->getTrace()[0]['function'], "\n";
    }
}

final class Box {
    public mixed $value = null;
    public function get() { return $this->value; }
    public function diff(int $a, int $b): int { return $a - $b; }
}
function methodSwap(Box $box, $a, $b) { return $box->diff($b, $a); }
function readBox(Box $box) { return $box->get(); }
function readSlot(Box $box) { return $box->value; }
function strings() { return 'a literal'; }
function arrays() { return [1, 2]; }
final class Token {
    public static int $drops = 0;
    public function __destruct() { self::$drops++; }
}

$b = new Box;
$b->value = str_repeat('abc', 10);
for ($i = 0; $i < 48; ++$i) {
    $s = readBox($b);
    $x = readSlot($b);
    $diff = methodSwap($b, $i, 5);
    $text = strings();
    $array = arrays();
}
var_dump($s, $x, $diff, $text, $array);
$b->value = ['key' => [1]];
$copy = readBox($b);
$copy['key'][] = 2;
var_dump(readSlot($b), $copy);
$alias =& $b->value;
$alias = 'alias';
$copy = readBox($b);
$alias = 'changed';
var_dump($copy, readBox($b));
unset($b->value);
try { readBox($b); }
catch (Error $e) { echo $e->getMessage(), ' ', $e->getTrace()[0]['function'], "\n"; }

for ($i = 0; $i < 10000; ++$i) {
    $b->value = new Token;
    $object = readBox($b);
    if ($object !== readSlot($b)) { echo 'identity lost'; }
    unset($b->value);
    if (Token::$drops !== $i) { echo 'early drop'; }
    unset($object);
}
echo 'drops=', Token::$drops, "\n";

#[AllowDynamicProperties] class Dynamic {}
class Hooked { public string $value { get { echo 'hook '; return 'hooked'; } } }
class Magic { public function __get($key) { echo 'magic '; return $key; } }
class Base { public $value = 'base'; public function get() { return $this->value; } }
class Child extends Base { public function get() { echo 'override '; return 'child'; } }
function field($o) { return $o->value; }
function callGet(Base $o) { return $o->get(); }
$base = new Base;
for ($i = 0; $i < 48; ++$i) { $s = field($base); $x = callGet($base); }
$d = new Dynamic;
$d->value = 'dynamic';
var_dump(field($d), field(new Hooked), field(new Magic), callGet(new Child));

require __DIR__ . '/guarded.php';
