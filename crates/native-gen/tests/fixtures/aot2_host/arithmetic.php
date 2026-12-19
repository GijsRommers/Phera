<?php
// Untyped arithmetic on the edges of every representation.
function ops($a, $b) {
  $r = [];
  try { $r[] = $a + $b; } catch (Throwable $e) { $r[] = $e->getMessage(); }
  try { $r[] = $a - $b; } catch (Throwable $e) { $r[] = $e->getMessage(); }
  try { $r[] = $a * $b; } catch (Throwable $e) { $r[] = $e->getMessage(); }
  try { $r[] = $a / $b; } catch (Throwable $e) { $r[] = $e->getMessage(); }
  try { $r[] = $a % $b; } catch (Throwable $e) { $r[] = $e->getMessage(); }
  try { $r[] = $a & $b; $r[] = $a | $b; $r[] = $a ^ $b; } catch (Throwable $e) { $r[] = $e->getMessage(); }
  try { $r[] = $a << $b; } catch (Throwable $e) { $r[] = $e->getMessage(); }
  try { $r[] = $a >> $b; } catch (Throwable $e) { $r[] = $e->getMessage(); }
  return $r;
}
function cmp($a, $b) { return [$a == $b, $a != $b, $a < $b, $a <= $b, $a > $b, $a >= $b, $a <=> $b, $a === $b, $a !== $b]; }
function step($a) { $b = $a; $b++; $c = $a; $c--; return [$b, $c, $a ? 1 : 0, !$a]; }
$ints = [0, 1, -1, 3, 7, 15, 16, 63, 64, 100, -100, (1 << 46), (1 << 47) - 1, 1 << 47, -(1 << 47), -(1 << 47) - 1, PHP_INT_MAX, PHP_INT_MIN, PHP_INT_MAX - 1];
$others = [0.0, -0.0, 0.5, 1.0, -1.5, 1e300, INF, -INF, NAN, 4294967296.0, null, true, false, '', '0', '7', '1.5', 'abc', '7abc'];
ini_set('precision', 17);
$seen = '';
set_error_handler(function ($no, $message) use (&$seen) { $seen .= $message . "\n"; return true; });
$all = array_merge($ints, $others);
foreach ($all as $a) { foreach ($all as $b) { ob_start(); var_dump(ops($a, $b), cmp($a, $b)); $seen .= ob_get_clean(); } ob_start(); if ($a !== 'abc' && $a !== '7abc' && $a !== '' && $a === $a) { var_dump(step($a)); } $seen .= ob_get_clean(); }
echo $seen;

// A NaN deciding a condition warns at the operator, including the second
// operand of xor. Only empty() coerces the value in nanQuiet.
function nanBranch(float $v) { return $v ? 1 : 0; }
function nanPath($a) { return $a['key'] ? 1 : 0; }
function nanNot($v) { return !$v; }
function nanBool($v) { return (bool) $v; }
function nanXor($a, $b) { return ($a xor $b); }
function nanQuiet($a) { return [empty($a['key']), $a['key'] ?? 0]; }
set_error_handler(function ($severity, $message, $file, $line) {
  echo "$line $message\n";
  return true;
});
foreach ([0.0, NAN, 0.5] as $v) {
  $a = ['key' => $v];
  var_dump(nanBranch($v), nanPath($a), nanNot($v), nanBool($v), nanXor($v, $v), nanQuiet($a));
}
