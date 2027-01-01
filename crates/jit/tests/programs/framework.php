<?php
declare(strict_types=1);

function choose($x, $fallback = 8) { if ($x === null) return $fallback; return $x; }
function branch($x) { if ($x) return 7; return -1; }
function present($x = null) { return isset($x); }
function same($x) { return $x === false; }
function smaller($x) { return $x < true; }
function item($a, $k) { return $a[$k]; }
function literalKey($a) { return $a['key']; }
function contains($a, $k) { return isset($a[$k]); }
function lookup($a, $k, $fallback = null) { return $a[$k] ?? $fallback; }
function diff4(int $a, int $b, int $c, int $d): int { return ($a - $b + $c) * $d; }
function direct4($a, $b, $c, $d) { return diff4($d, $b, $a, $c); }
function guarded($n) {
    try {
        if ($n > 1) return $n + 2;
        throw new Exception('cold');
    } catch (Throwable $e) { return $e->getMessage(); }
}
function cleanup($n) {
    try { if ($n > 1) return $n + 2; throw new Exception('cold'); }
    catch (Throwable $e) { return $e->getMessage(); }
    finally { echo 'finally '; }
}
final class Box {
    public mixed $value = null;
    public int $n = 0;
    function put($v) { $this->value = $v; return $this; }
    function setInt($v = 5) { $this->n = $v; }
    function putIf($test, $v) { if ($test) $this->value = $v; }
    function get($fallback) { return $this->value ?? $fallback; }
    function subtract($a, $b, $c) { return $a - $b - $c; }
}
function method3(Box $o, $x, $y) { return $o->subtract($y, $x, $x); }
final class Token {
    function __construct(private Box $box) {}
    function __destruct() { echo 'drop ', $this->box->value, "\n"; }
}
$b = new Box;
$a = ['key' => 'string', 1 => 'one', '01' => 'padded', 'empty' => null];
// Warm independently so heat counter collisions cannot hide dispatch.
for ($i = 0; $i < 48; ++$i) $b->put($i);
for ($i = 0; $i < 48; ++$i) $b->putIf(false, -1);
for ($i = 0; $i < 48; ++$i) $b->setInt();
for ($i = 0; $i < 48; ++$i) $v[] = $b->get(7);
for ($i = 0; $i < 48; ++$i) $v[] = branch($i);
for ($i = 0; $i < 48; ++$i) $v[] = choose(null);
for ($i = 0; $i < 48; ++$i) $v[] = present($i);
for ($i = 0; $i < 48; ++$i) $v[] = same(false);
for ($i = 0; $i < 48; ++$i) $v[] = smaller(true);
for ($i = 0; $i < 48; ++$i) $v[] = item($a, 'key');
for ($i = 0; $i < 48; ++$i) $v[] = literalKey($a);
for ($i = 0; $i < 48; ++$i) $v[] = contains($a, 1);
for ($i = 0; $i < 48; ++$i) $v[] = lookup($a, '01');
for ($i = 0; $i < 48; ++$i) $v[] = guarded($i);
for ($i = 0; $i < 48; ++$i) $v[] = direct4(3, 5, 7, $i);
for ($i = 0; $i < 48; ++$i) $v[] = method3($b, 4, $i);
var_dump($v);
set_error_handler(function ($errno, $message, $file, $line) { echo "$line $message\n"; });
foreach ([null, false, true, 0, 0.0, -0.0, NAN, '0', '', 'word', [], [1], new stdClass] as $x) {
    var_dump(branch($x), choose($x, null), present($x), same($x), smaller($x));
}
restore_error_handler();
var_dump(choose(null), choose(null, null), present(), guarded(0), cleanup(3), cleanup(0));
foreach (['key', '1', '01', 'empty', 'absent'] as $k) {
    var_dump(contains($a, $k), lookup($a, $k, 'default'));
}
$ref = 'first';
$a['key'] =& $ref;
$copy = item($a, 'key');
$ref = 'later';
var_dump($copy, literalKey($a), item([PHP_INT_MIN], 0));
set_error_handler(function ($errno, $message) { echo $message, "\n"; });
var_dump(item($a, 'absent'));
restore_error_handler();
$b->put(new Token($b));
$b->putIf(false, 'wrong');
$b->put('after');
$alias =& $b->value;
$b->put('alias');
var_dump($alias);
try { $b->setInt('bad'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { direct4(1, -1, 1, PHP_INT_MAX); }
catch (TypeError $e) { echo $e->getMessage(), ' ', $e->getTrace()[0]['function'], "\n"; }


class MagicSetter {
    function __set($name, $value) { echo "magic $name $value\n"; }
    function assign($x) { $this->n = $x; }
}
class HookSetter {
    public int $n { set { echo "hook $value\n"; $this->n = $value; } }
    function assign($x) { $this->n = $x; }
}
final class Locked {
    public readonly int $n;
    function assign($x) { $this->n = $x; }
}
foreach ([new MagicSetter, new HookSetter, new Locked] as $box) {
    for ($i = 0; $i < 32; ++$i) {
        try { $box->assign($i); } catch (Error $e) { echo $e->getMessage(), "\n"; }
    }
}
