--TEST--
A loop of calls lends each argument: one variable twice, references, temporaries, warnings and errors
--FILE--
<?php
// The same variable twice, references, arguments kept by a call, warnings and errors, in loops that run long.
class D { public function __construct(public string $n) {} public function __destruct() { echo "~{$this->n} "; } }
function f(int $n, $s, $a) { $out = [];
  for ($i = 0; $i < $n; ++$i) { $x = strcmp($s, $s); $y = max($a, $a); $z = max($i, 3, $i); $w = min($a); $a2 = array_merge($a, $a); $t = strtr($s, "a", "b"); $u = str_replace($s, $s, $s); $k = array_unique($a2);
    if ($i % 40 == 0) { $out[] = [$x, $y, $z, $w, $a2, $t, $u, $k]; } }
  return $out; }
echo md5(serialize(f(200, "abcabc", [3, 1, 2]))), "\n";
function g(int $n, $s) { $r = &$s; $q = 0; for ($i = 0; $i < $n; ++$i) { $q += strlen(trim($r)); $s = $s . ($i % 50 ? "" : "x"); $s = trim($s); } return [$q, $s]; }
var_dump(g(300, " a b "));
function h(int $n) { $o = new D("late"); $l = 0; for ($i = 0; $i < $n; ++$i) { $v = [new D((string)$i)]; $l += count(array_values($v)); $v = array_values($v); $v = str_pad("x", 3); } echo "\n"; return $l; }
echo h(100), "\n";
function w(int $n) { $s = 0; for ($i = 0; $i < $n; ++$i) { $x = array_combine([1], $i == 150 ? [1, 2] : [$i]); $s += $x[1]; } return $s; }
try { w(200); } catch (ValueError $e) { echo $e->getMessage(), " ", $e->getLine(), "\n", $e->getTrace()[0]["function"], "\n"; }
function v(int $n, $s) { $k = ""; for ($i = 0; $i < $n; ++$i) { $k = str_repeat($s, 3 - ($i == 150) * 5); } return $k; }
try { v(200, "ab"); } catch (ValueError $e) { echo $e->getMessage(), "\n", $e->getTrace()[0]["function"], "\n"; }
function u(int $n, $s) { $k = 0; for ($i = 0; $i < $n; ++$i) { if ($i == 150) { $s = "12abc"; } $k += hexdec($s); } return $k; }
echo @u(200, "ff"), "\n"; echo u(200, "ff"), "\n";
function un(int $n) { for ($i = 0; $i < $n; ++$i) { if ($i > 197) { unset($z); } else { $z = "a"; } $r = strcmp("a", $z ?? "q"); if ($i > 197) { $r = trim($z); } } return $r; }
var_dump(un(200));
function many(int $n, $a) { $s = 0; for ($i = 0; $i < $n; ++$i) { $b = [$i % 7, 5, 3]; sort($b); $s += $b[0]; $c = array_slice($a, 1, 2, true); $s += count($c) + array_sum($c); $m = max($b); $s += $m; $a[] = $i % 3; if (count($a) > 9) { $a = array_reverse($a); array_pop($a); } } return [$s, $a]; }
echo json_encode(many(500, [4, 5, 6])), "\n";
--EXPECTF--
89e7eb0e077e8285ac08496acbb1b4bd
array(2) {
  [0]=>
  int(2243)
  [1]=>
  string(10) "a b xxxxxx"
}
~0 ~1 ~2 ~3 ~4 ~5 ~6 ~7 ~8 ~9 ~10 ~11 ~12 ~13 ~14 ~15 ~16 ~17 ~18 ~19 ~20 ~21 ~22 ~23 ~24 ~25 ~26 ~27 ~28 ~29 ~30 ~31 ~32 ~33 ~34 ~35 ~36 ~37 ~38 ~39 ~40 ~41 ~42 ~43 ~44 ~45 ~46 ~47 ~48 ~49 ~50 ~51 ~52 ~53 ~54 ~55 ~56 ~57 ~58 ~59 ~60 ~61 ~62 ~63 ~64 ~65 ~66 ~67 ~68 ~69 ~70 ~71 ~72 ~73 ~74 ~75 ~76 ~77 ~78 ~79 ~80 ~81 ~82 ~83 ~84 ~85 ~86 ~87 ~88 ~89 ~90 ~91 ~92 ~93 ~94 ~95 ~96 ~97 ~98 ~99 
~late 100
array_combine(): Argument #1 ($keys) and argument #2 ($values) must have the same number of elements 13
array_combine
str_repeat(): Argument #2 ($times) must be greater than or equal to 0
str_repeat
3862050
3862050

Warning: Undefined variable $z in %s on line 19

Deprecated: trim(): Passing null to parameter #1 ($string) of type string is deprecated in %s on line 19

Warning: Undefined variable $z in %s on line 19

Deprecated: trim(): Passing null to parameter #1 ($string) of type string is deprecated in %s on line 19
string(0) ""
[8163,[1,5,6,0,1,2,0,1,2]]
