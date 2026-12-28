--TEST--
Local return types under strict typing
--FILE--
<?php
declare(strict_types=1);

function check(int $x): bool { return is_int($x); }
function overflow(int $x): int { return $x + 1; }
function widen(int $x): float { return $x; }
function byRef(int &$x): int { $x = "12"; return $x; }
function alias(int $x): bool { $y =& $x; $y = "12"; return is_int($x); }
function dynamic(int $x): int { extract(["x" => "12"]); return $x; }
function variable(int $x, string $name): bool { $$name = false; return is_int($x); }
function merged(int $x, bool $change): bool {
    if ($change) $x = "12";
    return is_int($x);
}
class Box {
    public int $n;
    function read(): int { return $this->n; }
}
class Watch {
    function __construct(public string $name) {}
    function __destruct() { echo "drop ", $this->name, "\n"; }
}
function owner(bool $ok): bool {
    $a = new Watch("a");
    $b = new Watch("b");
    if (!$ok) throw new Exception("thrown");
    return $a !== $b;
}
var_dump(check(1), widen(3), alias(1), variable(1, 'x'), merged(1, true), merged(1, false));
$x = 1;
try { byRef($x); } catch (TypeError $e) { echo "reference\n"; }
var_dump($x);
try { dynamic(1); } catch (TypeError $e) { echo "extract\n"; }
try { overflow(PHP_INT_MAX); } catch (TypeError $e) { echo "overflow\n"; }
try { (new Box)->read(); } catch (Error $e) { echo $e->getMessage(), "\n"; }
var_dump(owner(true));
try { owner(false); } catch (Exception $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
bool(true)
float(3)
bool(false)
bool(false)
bool(false)
bool(true)
reference
string(2) "12"
extract
overflow
Typed property Box::$n must not be accessed before initialization
drop a
drop b
bool(true)
drop a
drop b
thrown
