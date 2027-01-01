--TEST--
Loaders that load: a long chain of parents, and loaders 300 deep
--FILE--
<?php
$depth = $deepest = 0; $order = [];
spl_autoload_register(function ($name) use (&$depth, &$deepest, &$order) {
    $deepest = max($deepest, ++$depth);
    [$kind, $number] = [$name[0], (int) substr($name, 1)];
    if (count($order) < 6) $order[] = $name;
    if ($kind === 'P') eval("class P$number" . ($number ? ' extends P' . ($number - 1) : '') . " { const N$number = $number; }");
    if ($kind === 'Q') { if ($number) { $next = 'Q' . ($number - 1); new $next; } eval("class Q$number {}"); }
    if ($kind === 'X') { if (!$number) throw new Exception('bottom of ' . count(debug_backtrace())); $next = 'X' . ($number - 1); new $next; }
    $depth--;
});
new P300; echo $deepest, ' ', count(class_parents('P300')), ' ', P300::N0 + P300::N300, ' ', implode(' ', $order), "\n";
$deepest = 0; $order = [];
new Q300; echo $deepest, ' ', implode(' ', $order), ' ', var_export(class_exists('Q0', false), true), "\n";
$deepest = $depth = 0;
try { new X300; } catch (Exception $e) { echo $e->getMessage(), ' ', count($e->getTrace()), ' ', $deepest, "\n"; }
$depth = 0;
try { new X300; } catch (Exception $e) { echo $e->getMessage(), "\n"; }
--EXPECT--
301 300 300 P300 P299 P298 P297 P296 P295
301 Q300 Q299 Q298 Q297 Q296 Q295 true
bottom of 301 301 301
bottom of 301
