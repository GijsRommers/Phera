--TEST--
A condition keeps no object alive that it only tested
--FILE--
<?php
class D { public function __destruct() { echo '~ '; } }
$forms = [
    'if ($c ?? null) {}', 'if ($c ?: 0) {}', 'if ($k ? $c : 0) {}', 'if ($k ? 0 : $c) {}',
    'if ((bool) $c) {}', 'if (!($c ?? null)) {}', 'if (($c ?? null) && $k) {}', 'if (($c ?? null) || $k) {}',
    'if (($c ?? null) xor $k) {}', 'if (!$k) {} elseif ($c ?? null) {}', 'if ($k ? ($c ?? null) : 0) {}',
    'if (($c ?? null) instanceof D) {}', 'if ([$c][0] ?? null) {}', 'if ((array) $c) {}', 'if ($c ??= null) {}',
    'while ($c ?? null) { break; }', 'while ($c ?: 0) { break; }',
    'do { if ($i++) break; } while ($c ?? null);', 'do { if ($i++) break; } while ($c ?: 0);',
    'for (; $c ?? null; ) { break; }', 'for (; $k, $c ?: 0; ) { break; }', 'for ($c ?? null; $i < 1; $i++, $c ?? null) {}',
    'foreach ((array) $c as $x) {}', 'foreach ($c ?? [] as $x) {}', 'foreach ($c ?: [] as $x) { break; }',
    'switch ($c ?? null) {}', 'switch ($c ?? null) { case 1: break; default: }', 'switch ($c ?: 0) { case $c: break; }',
    'switch ($k ? $c : 0) { default: }', 'switch (true) { case $c ?? null: break; }',
    '$r = match ($c ?? null) { default => 1 };', '$r = match (true) { ($c ?? null) != null => 1 };',
    '$r = ($c ?? null) ? 1 : 2;', '$r = (bool) ($c ?? null);', '$r = !($c ?? null);', '$c ?? null;', '($c ?? null) or $k;',
    'try { if ($c ?? null) {} } finally { echo "finally "; }',
];
foreach ($forms as $n => $form) {
    eval("function f$n(\$k, \$i) { \$c = new D; \$w = WeakReference::create(\$c); $form \$c = null; echo \$w->get() === null ? 'gone' : 'ALIVE', ' '; }");
    "f$n"(true, 0);
    echo $form, "\n";
}
--EXPECTF--
~ gone if ($c ?? null) {}
~ gone if ($c ?: 0) {}
~ gone if ($k ? $c : 0) {}
~ gone if ($k ? 0 : $c) {}
~ gone if ((bool) $c) {}
~ gone if (!($c ?? null)) {}
~ gone if (($c ?? null) && $k) {}
~ gone if (($c ?? null) || $k) {}
~ gone if (($c ?? null) xor $k) {}
~ gone if (!$k) {} elseif ($c ?? null) {}
~ gone if ($k ? ($c ?? null) : 0) {}
~ gone if (($c ?? null) instanceof D) {}
~ gone if ([$c][0] ?? null) {}
~ gone if ((array) $c) {}
~ gone if ($c ??= null) {}
~ gone while ($c ?? null) { break; }
~ gone while ($c ?: 0) { break; }
~ gone do { if ($i++) break; } while ($c ?? null);
~ gone do { if ($i++) break; } while ($c ?: 0);
~ gone for (; $c ?? null; ) { break; }
~ gone for (; $k, $c ?: 0; ) { break; }
~ gone for ($c ?? null; $i < 1; $i++, $c ?? null) {}
~ gone foreach ((array) $c as $x) {}
~ gone foreach ($c ?? [] as $x) {}
~ gone foreach ($c ?: [] as $x) { break; }
~ gone switch ($c ?? null) {}

Notice: Object of class D could not be converted to int in %s(19) : eval()'d code on line 1
~ gone switch ($c ?? null) { case 1: break; default: }
~ gone switch ($c ?: 0) { case $c: break; }
~ gone switch ($k ? $c : 0) { default: }
~ gone switch (true) { case $c ?? null: break; }
~ gone $r = match ($c ?? null) { default => 1 };
~ gone $r = match (true) { ($c ?? null) != null => 1 };
~ gone $r = ($c ?? null) ? 1 : 2;
~ gone $r = (bool) ($c ?? null);
~ gone $r = !($c ?? null);
~ gone $c ?? null;
~ gone ($c ?? null) or $k;
finally ~ gone try { if ($c ?? null) {} } finally { echo "finally "; }
