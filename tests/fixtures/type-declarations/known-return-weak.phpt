--TEST--
Local return types under weak typing
--FILE--
<?php
declare(strict_types=0);
function identity(int $value): int { return $value; }
function coercion(int $x): int { $x = "42"; return $x; }
function late(int $x): bool {
    $mutate = function () use (&$x) { $x = null; };
    $mutate();
    return is_int($x);
}
function optional(?int $n = null): bool { return is_int($n); }
function copyOf(array $a): array { return $a; }
function throughFinally(string $s): string {
    try { return $s; } finally { $s = 0; }
}
var_dump(identity("17"), coercion(2), late(3), optional(), optional("5"), throughFinally(5));
$a = [1];
$b = copyOf($a);
$b[0] = 2;
var_dump($a[0], $b[0]);
--EXPECT--
int(17)
int(42)
bool(false)
bool(false)
bool(true)
string(1) "5"
int(1)
int(2)
