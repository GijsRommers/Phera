--TEST--
What one arm of a condition cleared is still there after another arm
--FILE--
<?php
class D { static $log = ''; function __destruct() { D::$log .= 'd'; } }
class T { function m($x) { return $x; } }
function t($x) { return $x; }
function n($x) { return null; }
function z($x) { return 0; }

$values = ['t(1)', '(new T)->m(1)', 't([$c])', '[$c]', '1'];
$expressions = [
    'X ? Y : Z',
    'X ?? Y',
    'X ?: Y',
    'X && Y',
    'X || Y',
    '(X ? 1 : 0) + z(Y)',
    '[X ?? Y, Z]',
    'z(X ? Y : Z)',
    'match (true) { X => Y, default => Z }',
    'match (1) { 1 => X, default => Y }',
    'match (1) { 2 => X, default => Y }',
    'X |> (fn($q) => 1)',
    't(X)?->foo(Y)',
    '$q[z(X)] ??= Y',
    '!X ? Y : Z',
    'X === Y ? 1 : Z',
    'X ? (Y ?: Z) : 3',
    '(X ? Y : 3) ?: Z',
    'isset($o[X], $o[Y])',
    '$n[t(X)] ??= Y',
    '$n?->foo(X, Y)',
    '($o[t(X)] ?? 1) . z(Y)',
    'z(X) ?: (X && Y)',
    '!(X && Y) || Z',
    'empty($o[X ? Y : 1])',
    'X xor Y',
];
$statements = [
    'if (X) { } elseif (Y) { }',
    'if (X && Y) { $c = null; D::$log .= "i"; }',
    'if (X || Y) { $c = null; D::$log .= "i"; } else { $c = null; D::$log .= "j"; }',
    'while (X && Y) { $c = null; D::$log .= "i"; break; }',
    'for (; X ? Y : 0;) { $c = null; D::$log .= "i"; break; }',
    'foreach (X ? [Y] : [] as $q) { $c = null; D::$log .= "i"; }',
    'switch (X) { case Y: $c = null; D::$log .= "i"; break; default: $c = null; D::$log .= "j"; }',
    'echo z(X) ? "" : z(Y) && "";',
    'do { $c = null; D::$log .= "i"; } while (0 && (X || Y));',
    'if (!X && !Y) { $c = null; } D::$log .= "i";',
    'if (isset($o[X]) || Y) { $c = null; } D::$log .= "i";',
    'if ((X ?? Y) instanceof D) { $c = null; } D::$log .= "i";',
    'X ? Y : 1; D::$log .= "i";',
    'X && Y; $c = null; D::$log .= "i";',
    'match (true) { X => 1, Y => 2, default => 3 }; $c = null; D::$log .= "i";',
    '$q = [X ?: Y => Y]; $q = null; $c = null; D::$log .= "i";',
    '$f = fn() => X ? Y : X; $f(); $f = null; $c = null; D::$log .= "i";',
];
foreach ([...$expressions, ...$statements] as $form) {
    $function = in_array($form, $statements) ? "$form \$x = null;" : "\$x = $form; \$x = null;";
    $logs = [];
    foreach ($values as $x) {
        foreach ($values as $y) {
            foreach (str_contains($form, 'Z') ? $values : [''] as $z) {
                $code = strtr($function, ['X' => $x, 'Y' => $y, 'Z' => $z]);
                $run = eval("return function (\$c) { $code \$q = null; \$c = null; D::\$log .= 'e'; };");
                D::$log = '';
                try {
                    @$run(new D);
                } catch (Error $error) {
                    D::$log .= '!';
                    unset($error);
                }
                $logs[] = D::$log;
            }
        }
    }
    echo $form, "\n    ";
    foreach (array_count_values($logs) as $log => $times) {
        echo $times, ' ', $log, ', ';
    }
    echo md5(implode(' ', $logs)), "\n";
}
--EXPECT--
X ? Y : Z
    125 de, deab1aa424c2c28ef12390f86f26e8ec
X ?? Y
    25 de, 831ecdee88596b71402ba617dcefd1e8
X ?: Y
    25 de, 831ecdee88596b71402ba617dcefd1e8
X && Y
    25 de, 831ecdee88596b71402ba617dcefd1e8
X || Y
    25 de, 831ecdee88596b71402ba617dcefd1e8
(X ? 1 : 0) + z(Y)
    25 de, 831ecdee88596b71402ba617dcefd1e8
[X ?? Y, Z]
    125 de, deab1aa424c2c28ef12390f86f26e8ec
z(X ? Y : Z)
    125 de, deab1aa424c2c28ef12390f86f26e8ec
match (true) { X => Y, default => Z }
    125 de, deab1aa424c2c28ef12390f86f26e8ec
match (1) { 1 => X, default => Y }
    25 de, 831ecdee88596b71402ba617dcefd1e8
match (1) { 2 => X, default => Y }
    25 de, 831ecdee88596b71402ba617dcefd1e8
X |> (fn($q) => 1)
    25 de, 831ecdee88596b71402ba617dcefd1e8
t(X)?->foo(Y)
    25 !d, 33b26933f321c252fc216fdbb51c64b3
$q[z(X)] ??= Y
    25 de, 831ecdee88596b71402ba617dcefd1e8
!X ? Y : Z
    125 de, deab1aa424c2c28ef12390f86f26e8ec
X === Y ? 1 : Z
    125 de, deab1aa424c2c28ef12390f86f26e8ec
X ? (Y ?: Z) : 3
    125 de, deab1aa424c2c28ef12390f86f26e8ec
(X ? Y : 3) ?: Z
    125 de, deab1aa424c2c28ef12390f86f26e8ec
isset($o[X], $o[Y])
    25 de, 831ecdee88596b71402ba617dcefd1e8
$n[t(X)] ??= Y
    9 de, 6 ed, 10 !d, 99f806714e20a5556c9179163ebdfb09
$n?->foo(X, Y)
    25 de, 831ecdee88596b71402ba617dcefd1e8
($o[t(X)] ?? 1) . z(Y)
    25 de, 831ecdee88596b71402ba617dcefd1e8
z(X) ?: (X && Y)
    25 de, 831ecdee88596b71402ba617dcefd1e8
!(X && Y) || Z
    125 de, deab1aa424c2c28ef12390f86f26e8ec
empty($o[X ? Y : 1])
    25 de, 831ecdee88596b71402ba617dcefd1e8
X xor Y
    25 de, 831ecdee88596b71402ba617dcefd1e8
if (X) { } elseif (Y) { }
    25 de, 831ecdee88596b71402ba617dcefd1e8
if (X && Y) { $c = null; D::$log .= "i"; }
    25 die, 4ee1826991b526e659102a48d3ad6d27
if (X || Y) { $c = null; D::$log .= "i"; } else { $c = null; D::$log .= "j"; }
    25 die, 4ee1826991b526e659102a48d3ad6d27
while (X && Y) { $c = null; D::$log .= "i"; break; }
    25 die, 4ee1826991b526e659102a48d3ad6d27
for (; X ? Y : 0;) { $c = null; D::$log .= "i"; break; }
    25 die, 4ee1826991b526e659102a48d3ad6d27
foreach (X ? [Y] : [] as $q) { $c = null; D::$log .= "i"; }
    15 die, 10 ide, ddd5a1d403a608dc1a23d3318608452d
switch (X) { case Y: $c = null; D::$log .= "i"; break; default: $c = null; D::$log .= "j"; }
    9 die, 6 dje, 6 jde, 4 ide, 97d00d3ceaad65faf28ca79075904a93
echo z(X) ? "" : z(Y) && "";
    25 de, 831ecdee88596b71402ba617dcefd1e8
do { $c = null; D::$log .= "i"; } while (0 && (X || Y));
    25 die, 4ee1826991b526e659102a48d3ad6d27
if (!X && !Y) { $c = null; } D::$log .= "i";
    25 ide, 4ca6e0e672913004ff0cf017676f35c1
if (isset($o[X]) || Y) { $c = null; } D::$log .= "i";
    25 die, 4ee1826991b526e659102a48d3ad6d27
if ((X ?? Y) instanceof D) { $c = null; } D::$log .= "i";
    25 ide, 4ca6e0e672913004ff0cf017676f35c1
X ? Y : 1; D::$log .= "i";
    25 ide, 4ca6e0e672913004ff0cf017676f35c1
X && Y; $c = null; D::$log .= "i";
    25 die, 4ee1826991b526e659102a48d3ad6d27
match (true) { X => 1, Y => 2, default => 3 }; $c = null; D::$log .= "i";
    25 die, 4ee1826991b526e659102a48d3ad6d27
$q = [X ?: Y => Y]; $q = null; $c = null; D::$log .= "i";
    15 die, 10 !d, d0a3ab055051ee9529230e7936ed45e4
$f = fn() => X ? Y : X; $f(); $f = null; $c = null; D::$log .= "i";
    25 die, 4ee1826991b526e659102a48d3ad6d27
