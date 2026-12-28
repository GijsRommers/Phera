--TEST--
array_merge_recursive() and array_replace_recursive() of references in both arrays
--FILE--
<?php
function t($n, $f) { try { echo $n, ' ', @json_encode($f(), JSON_PARTIAL_OUTPUT_ON_ERROR), "\n"; } catch (Error $e) { echo $n, ' ', $e->getMessage(), "\n"; } }
$x = 1; $l = [1, 2]; $held = ['a' => &$x, 'b' => &$l, 'c' => 3];
foreach (['array_merge_recursive', 'array_replace_recursive'] as $f) {
  t("$f held self", fn() => $f($held, $held));
  t("$f held other", fn() => $f($held, ['a' => &$x, 'b' => 2]));
  t("$f held arrays", function () use ($f, &$l) { $a = ['b' => &$l]; return $f($a, ['b' => &$l]); });
  t("$f held third", fn() => $f($held, $held, $held));
  t("$f same array", fn() => $f(['b' => $l], ['b' => $l]));
  t("$f ended", function () use ($f) { $a = ['a' => 1, 'b' => [1, 'z' => [2]]]; $q = &$a['a']; $r = &$a['b']; $s = &$a['b']['z']; unset($q, $r, $s); return $f($a, $a); });
  t("$f in itself", function () use ($f) { $a = ['a' => 1]; $a['s'] = &$a; return $f($a, $a); });
  t("$f in itself once", function () use ($f) { $a = ['a' => 1]; $a['s'] = &$a; return $f(['s' => [1]], $a); });
  t("$f in itself first", function () use ($f) { $a = ['a' => 1]; $a['s'] = &$a; return $f($a, ['s' => ['s' => ['s' => 5]]]); });
  t("$f crossed", function () use ($f) { $a = ['a' => 1]; $b = ['b' => &$a]; $a['b'] = &$b; return $f($a, $b); });
  t("$f deep", function () use ($f) { $a = ['x' => ['x' => ['x' => 1]]]; $r = &$a['x']['x']; return $f($a, $a); });
  t("$f reference both", function () use ($f) { $v = ['q' => 1]; $a = ['x' => &$v]; $b = ['x' => &$v]; $c = $f($a, $b); $c['x']['q'] = 9; return [$v, $c]; });
}
--EXPECT--
array_merge_recursive held self {"a":[1,1],"b":[1,2,1,2],"c":[3,3]}
array_merge_recursive held other {"a":[1,1],"b":[1,2,2],"c":3}
array_merge_recursive held arrays {"b":[1,2,1,2]}
array_merge_recursive held third {"a":[1,1,1],"b":[1,2,1,2,1,2],"c":[3,3,3]}
array_merge_recursive same array {"b":[1,2,1,2]}
array_merge_recursive ended {"a":[1,1],"b":{"0":1,"z":[2,2],"1":1}}
array_merge_recursive in itself array_merge_recursive in itself Recursion detected
array_merge_recursive in itself once {"s":{"0":1,"a":1,"s":{"a":1,"s":null}},"a":1}
array_merge_recursive in itself first array_merge_recursive in itself first Recursion detected
array_merge_recursive crossed array_merge_recursive crossed Recursion detected
array_merge_recursive deep {"x":{"x":{"x":[1,1]}}}
array_merge_recursive reference both [{"q":1},{"x":{"q":9}}]
array_replace_recursive held self array_replace_recursive held self Recursion detected
array_replace_recursive held other {"a":1,"b":2,"c":3}
array_replace_recursive held arrays array_replace_recursive held arrays Recursion detected
array_replace_recursive held third array_replace_recursive held third Recursion detected
array_replace_recursive same array {"b":[1,2]}
array_replace_recursive ended {"a":1,"b":{"0":1,"z":[2]}}
array_replace_recursive in itself array_replace_recursive in itself Recursion detected
array_replace_recursive in itself once {"s":{"0":1,"a":1,"s":{"a":1,"s":null}},"a":1}
array_replace_recursive in itself first {"a":1,"s":{"a":1,"s":{"a":1,"s":5}}}
array_replace_recursive crossed array_replace_recursive crossed Recursion detected
array_replace_recursive deep array_replace_recursive deep Recursion detected
array_replace_recursive reference both [{"q":1},{"x":{"q":9}}]
