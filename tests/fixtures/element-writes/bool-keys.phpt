--TEST--
a bool as the key of an element, in every use of one
--FILE--
<?php
// Every place a path reads, writes, references or removes an element with a bool key, each twice (cold and warm).
set_error_handler(function ($n, $m, $f, $l) { echo "[$l] $m\n"; return true; });
class Box { public $list = ['zero', 'one', 'x' => ['a' => 1]]; public static $all = ['z', ['deep']]; public array $typed = [5, 6]; private $hidden = [[1, 2], [3, 4]];
  function hidden($a, $b) { return $this->hidden[$a][$b] ?? 'none'; }
  function ctx($stack, $key) { return $this->list[end($stack)][$key] ?? null; }
  function has($k) { return isset($this->list[$k]); }
  function hasInt(int $k) { return isset($this->list[$k]); }
  function hasStr(string $k) { return isset($this->list[$k]); } }
for ($i = 0; $i < 3; $i++) {
  $b = new Box; $a = ['zero', 'one', 'x' => ['y' => 5]]; $t = true; $f = false; $e = [];
  echo "read ", $a[$t], $a[$f], $b->list[$t], $b->list[$f], Box::$all[$f], Box::$all[$t][$f], "\n";
  var_dump($b->hidden($t, $f), $b->hidden($f, $t), $b->hidden($t, 7), $b->hidden(false, false));
  var_dump($b->ctx([], 'a'), $b->ctx(['x'], 'a'), $b->ctx(['q'], 'a'), $b->ctx([true], 0));
  var_dump(isset($a[$t]), isset($a[$f]), empty($a[$t]), $a[$t] ?? 'd', $e[$t] ?? 'd', isset($e[$f]), isset($b->list[$t][$f]));
  var_dump($e[$t], $b->list[$t][$f], $b->has($t), $b->has($f), $b->hasInt($t), $b->hasInt($f), $b->hasStr($t), $b->hasStr($f));
  $a[$t] = 'new'; $a[$f] = 'nul'; $b->list[$t] = 'pn'; $b->typed[$f] = 'tn'; Box::$all[$f] = $i; $e[$t][$f] = 1; $e[$t][] = 2; $c = $e[$f] = 'kept';
  var_dump($a, $b->list, $b->typed, Box::$all, $e, $c);
  $e[$t][$f]++; $e[$t][$f] .= 'z'; $r = &$b->list[$f]; $r = 'through'; $s = &$e[$t][$t]; $s = 9; unset($r, $s);
  var_dump($e, $b->list);
  unset($a[$t], $b->list[$f], $e[$t][$f], $e['no'][$t], Box::$all[2]); var_dump($a, $b->list, $e);
  $str = 'abc'; var_dump($str[$t] ?? 'n', isset($str[$t]), isset($str[$f])); var_dump($str[$t]);
  $n = null; var_dump($n[$t] ?? 'q', isset($n[$t])); var_dump($n[$t]); $int = 5; var_dump($int[$t] ?? 'q'); var_dump($int[$t]);
  try { $str[$t] = 'X'; var_dump($str); } catch (Error $x) { echo $x->getMessage(), "\n"; }
  $o = new ArrayObject(['p', 'q']); var_dump($o[$t], isset($o[$f]), $o[$f] ?? 'n'); $w = [null, false]; var_dump(isset($w[$f]), empty($w[$t]), $w[$f] ?? 'dn');
}
--EXPECT--
read onezeroonezerozdeep
int(3)
int(2)
string(4) "none"
int(1)
NULL
int(1)
NULL
string(1) "o"
bool(true)
bool(true)
bool(false)
string(3) "one"
string(1) "d"
bool(false)
bool(true)
[16] Undefined array key 1
[16] String offset cast occurred
NULL
string(1) "o"
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
array(3) {
  [0]=>
  string(3) "nul"
  [1]=>
  string(3) "new"
  ["x"]=>
  array(1) {
    ["y"]=>
    int(5)
  }
}
array(3) {
  [0]=>
  string(4) "zero"
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [0]=>
  string(2) "tn"
  [1]=>
  int(6)
}
array(2) {
  [0]=>
  int(0)
  [1]=>
  array(1) {
    [0]=>
    string(4) "deep"
  }
}
array(2) {
  [1]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  [0]=>
  string(4) "kept"
}
string(4) "kept"
array(2) {
  [1]=>
  array(2) {
    [0]=>
    string(2) "2z"
    [1]=>
    int(9)
  }
  [0]=>
  string(4) "kept"
}
array(3) {
  [0]=>
  string(7) "through"
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [0]=>
  string(3) "nul"
  ["x"]=>
  array(1) {
    ["y"]=>
    int(5)
  }
}
array(2) {
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [1]=>
  array(1) {
    [1]=>
    int(9)
  }
  [0]=>
  string(4) "kept"
}
string(1) "b"
bool(true)
bool(true)
[22] String offset cast occurred
string(1) "b"
string(1) "q"
bool(false)
[23] Trying to access array offset on null
NULL
string(1) "q"
[23] Trying to access array offset on int
NULL
[24] String offset cast occurred
string(3) "aXc"
string(1) "q"
bool(true)
string(1) "p"
bool(false)
bool(true)
string(2) "dn"
read onezeroonezero0deep
int(3)
int(2)
string(4) "none"
int(1)
NULL
int(1)
NULL
string(1) "o"
bool(true)
bool(true)
bool(false)
string(3) "one"
string(1) "d"
bool(false)
bool(true)
[16] Undefined array key 1
[16] String offset cast occurred
NULL
string(1) "o"
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
array(3) {
  [0]=>
  string(3) "nul"
  [1]=>
  string(3) "new"
  ["x"]=>
  array(1) {
    ["y"]=>
    int(5)
  }
}
array(3) {
  [0]=>
  string(4) "zero"
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [0]=>
  string(2) "tn"
  [1]=>
  int(6)
}
array(2) {
  [0]=>
  int(1)
  [1]=>
  array(1) {
    [0]=>
    string(4) "deep"
  }
}
array(2) {
  [1]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  [0]=>
  string(4) "kept"
}
string(4) "kept"
array(2) {
  [1]=>
  array(2) {
    [0]=>
    string(2) "2z"
    [1]=>
    int(9)
  }
  [0]=>
  string(4) "kept"
}
array(3) {
  [0]=>
  string(7) "through"
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [0]=>
  string(3) "nul"
  ["x"]=>
  array(1) {
    ["y"]=>
    int(5)
  }
}
array(2) {
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [1]=>
  array(1) {
    [1]=>
    int(9)
  }
  [0]=>
  string(4) "kept"
}
string(1) "b"
bool(true)
bool(true)
[22] String offset cast occurred
string(1) "b"
string(1) "q"
bool(false)
[23] Trying to access array offset on null
NULL
string(1) "q"
[23] Trying to access array offset on int
NULL
[24] String offset cast occurred
string(3) "aXc"
string(1) "q"
bool(true)
string(1) "p"
bool(false)
bool(true)
string(2) "dn"
read onezeroonezero1deep
int(3)
int(2)
string(4) "none"
int(1)
NULL
int(1)
NULL
string(1) "o"
bool(true)
bool(true)
bool(false)
string(3) "one"
string(1) "d"
bool(false)
bool(true)
[16] Undefined array key 1
[16] String offset cast occurred
NULL
string(1) "o"
bool(true)
bool(true)
bool(true)
bool(true)
bool(true)
bool(false)
array(3) {
  [0]=>
  string(3) "nul"
  [1]=>
  string(3) "new"
  ["x"]=>
  array(1) {
    ["y"]=>
    int(5)
  }
}
array(3) {
  [0]=>
  string(4) "zero"
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [0]=>
  string(2) "tn"
  [1]=>
  int(6)
}
array(2) {
  [0]=>
  int(2)
  [1]=>
  array(1) {
    [0]=>
    string(4) "deep"
  }
}
array(2) {
  [1]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  [0]=>
  string(4) "kept"
}
string(4) "kept"
array(2) {
  [1]=>
  array(2) {
    [0]=>
    string(2) "2z"
    [1]=>
    int(9)
  }
  [0]=>
  string(4) "kept"
}
array(3) {
  [0]=>
  string(7) "through"
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [0]=>
  string(3) "nul"
  ["x"]=>
  array(1) {
    ["y"]=>
    int(5)
  }
}
array(2) {
  [1]=>
  string(2) "pn"
  ["x"]=>
  array(1) {
    ["a"]=>
    int(1)
  }
}
array(2) {
  [1]=>
  array(1) {
    [1]=>
    int(9)
  }
  [0]=>
  string(4) "kept"
}
string(1) "b"
bool(true)
bool(true)
[22] String offset cast occurred
string(1) "b"
string(1) "q"
bool(false)
[23] Trying to access array offset on null
NULL
string(1) "q"
[23] Trying to access array offset on int
NULL
[24] String offset cast occurred
string(3) "aXc"
string(1) "q"
bool(true)
string(1) "p"
bool(false)
bool(true)
string(2) "dn"
