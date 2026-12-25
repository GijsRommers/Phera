--TEST--
References to new elements: $x = &$place[]
--FILE--
<?php
// `$x = &$place[]`
set_error_handler(function ($n, $m, $f, $l) { echo "[$l] $m\n"; return true; });
class L { public $opt = []; public array $typed = [1]; public static $st = []; private $p; public $full = [PHP_INT_MAX => 1]; public $nul; public $str = 'abc';
  function opt($ev, $n) { $this->opt[$ev] = []; for ($i = 0; $i < $n; $i++) { $c = &$this->opt[$ev][]; $c = function () use (&$c, $i) { return $i; }; } unset($c); return array_map(fn($f) => $f(), $this->opt[$ev]); }
  function typed() { $c = &$this->typed[]; $c = 'v'; $d = &$this->typed[]; unset($c); $this->typed[1] = 'w'; return [$this->typed, $d]; }
  function fresh() { $c = &$this->p['a']['b'][]; $c = 1; $d = &$this->nul[]; $d = 2; return [$this->p, $this->nul]; }
  function full() { try { $c = &$this->full[]; echo "no\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; } return $this->full; }
  function str() { try { $c = &$this->str[]; echo "no\n"; } catch (Error $e) { echo $e->getMessage(), "\n"; } }
  static function st() { $c = &self::$st[]; $c = count(self::$st); $d = &static::$st['k'][]; $d = 5; return self::$st; } }
function put(&$x, $v) { $old = $x; $x = $v; return $old; }
$keep = new class { function __destruct() { echo "bye\n"; } };
for ($i = 0; $i < 3; $i++) { $l = new L; if ($i == 2) $keep = null;
  var_dump($l->opt('e', 3), $l->typed(), $l->fresh(), $l->full(), L::st()); $l->str();
  $a = []; $r = &$a[]; var_dump($a); $r = 5; $r2 = &$a[]; $b = $a; $r2 = 6; $r = 7; var_dump($a, $b); unset($r, $r2);
  $a = [[1]]; $r = &$a[0][]; $r = 2; $s = &$a['n'][]; $s = 3; var_dump($a); unset($r, $s);
  var_dump(put($a[], 'sent'), put($l->opt['q'][], 'psent'), $a, $l->opt['q']);
  $copy = $l->opt; $z = &$l->opt['q'][]; $z = 'only here'; var_dump(count($copy['q']), count($l->opt['q'])); unset($z);
  $a = [3 => 'x']; $r = &$a[]; var_dump(array_keys($a)); $a = [-5 => 'x']; $r = &$a[]; var_dump(array_keys($a)); unset($r);
  foreach ([1, 2] as $a['list'][]) {} var_dump($a); [$a[], $a[]] = [1, 2]; var_dump($a);
}
--EXPECT--
Cannot add element to the array as the next element is already occupied
array(3) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
}
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    string(1) "w"
    [2]=>
    NULL
  }
  [1]=>
  NULL
}
array(2) {
  [0]=>
  array(1) {
    ["a"]=>
    array(1) {
      ["b"]=>
      array(1) {
        [0]=>
        int(1)
      }
    }
  }
  [1]=>
  array(1) {
    [0]=>
    int(2)
  }
}
array(1) {
  [9223372036854775807]=>
  int(1)
}
array(2) {
  [0]=>
  int(1)
  ["k"]=>
  array(1) {
    [0]=>
    int(5)
  }
}
[] operator not supported for strings
array(1) {
  [0]=>
  &NULL
}
array(2) {
  [0]=>
  &int(7)
  [1]=>
  &int(6)
}
array(2) {
  [0]=>
  &int(7)
  [1]=>
  &int(6)
}
array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    &int(2)
  }
  ["n"]=>
  array(1) {
    [0]=>
    &int(3)
  }
}
NULL
NULL
array(3) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["n"]=>
  array(1) {
    [0]=>
    int(3)
  }
  [1]=>
  string(4) "sent"
}
array(1) {
  [0]=>
  string(5) "psent"
}
int(1)
int(2)
array(2) {
  [0]=>
  int(3)
  [1]=>
  int(4)
}
array(2) {
  [0]=>
  int(-5)
  [1]=>
  int(-4)
}
array(3) {
  [-5]=>
  string(1) "x"
  [-4]=>
  NULL
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
}
array(5) {
  [-5]=>
  string(1) "x"
  [-4]=>
  NULL
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  [-3]=>
  int(1)
  [-2]=>
  int(2)
}
Cannot add element to the array as the next element is already occupied
array(3) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
}
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    string(1) "w"
    [2]=>
    NULL
  }
  [1]=>
  NULL
}
array(2) {
  [0]=>
  array(1) {
    ["a"]=>
    array(1) {
      ["b"]=>
      array(1) {
        [0]=>
        int(1)
      }
    }
  }
  [1]=>
  array(1) {
    [0]=>
    int(2)
  }
}
array(1) {
  [9223372036854775807]=>
  int(1)
}
array(3) {
  [0]=>
  int(1)
  ["k"]=>
  array(2) {
    [0]=>
    int(5)
    [1]=>
    int(5)
  }
  [1]=>
  int(3)
}
[] operator not supported for strings
array(1) {
  [0]=>
  &NULL
}
array(2) {
  [0]=>
  &int(7)
  [1]=>
  &int(6)
}
array(2) {
  [0]=>
  &int(7)
  [1]=>
  &int(6)
}
array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    &int(2)
  }
  ["n"]=>
  array(1) {
    [0]=>
    &int(3)
  }
}
NULL
NULL
array(3) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["n"]=>
  array(1) {
    [0]=>
    int(3)
  }
  [1]=>
  string(4) "sent"
}
array(1) {
  [0]=>
  string(5) "psent"
}
int(1)
int(2)
array(2) {
  [0]=>
  int(3)
  [1]=>
  int(4)
}
array(2) {
  [0]=>
  int(-5)
  [1]=>
  int(-4)
}
array(3) {
  [-5]=>
  string(1) "x"
  [-4]=>
  NULL
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
}
array(5) {
  [-5]=>
  string(1) "x"
  [-4]=>
  NULL
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  [-3]=>
  int(1)
  [-2]=>
  int(2)
}
bye
Cannot add element to the array as the next element is already occupied
array(3) {
  [0]=>
  int(0)
  [1]=>
  int(1)
  [2]=>
  int(2)
}
array(2) {
  [0]=>
  array(3) {
    [0]=>
    int(1)
    [1]=>
    string(1) "w"
    [2]=>
    NULL
  }
  [1]=>
  NULL
}
array(2) {
  [0]=>
  array(1) {
    ["a"]=>
    array(1) {
      ["b"]=>
      array(1) {
        [0]=>
        int(1)
      }
    }
  }
  [1]=>
  array(1) {
    [0]=>
    int(2)
  }
}
array(1) {
  [9223372036854775807]=>
  int(1)
}
array(4) {
  [0]=>
  int(1)
  ["k"]=>
  array(3) {
    [0]=>
    int(5)
    [1]=>
    int(5)
    [2]=>
    int(5)
  }
  [1]=>
  int(3)
  [2]=>
  int(4)
}
[] operator not supported for strings
array(1) {
  [0]=>
  &NULL
}
array(2) {
  [0]=>
  &int(7)
  [1]=>
  &int(6)
}
array(2) {
  [0]=>
  &int(7)
  [1]=>
  &int(6)
}
array(2) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    &int(2)
  }
  ["n"]=>
  array(1) {
    [0]=>
    &int(3)
  }
}
NULL
NULL
array(3) {
  [0]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["n"]=>
  array(1) {
    [0]=>
    int(3)
  }
  [1]=>
  string(4) "sent"
}
array(1) {
  [0]=>
  string(5) "psent"
}
int(1)
int(2)
array(2) {
  [0]=>
  int(3)
  [1]=>
  int(4)
}
array(2) {
  [0]=>
  int(-5)
  [1]=>
  int(-4)
}
array(3) {
  [-5]=>
  string(1) "x"
  [-4]=>
  NULL
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
}
array(5) {
  [-5]=>
  string(1) "x"
  [-4]=>
  NULL
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  [-3]=>
  int(1)
  [-2]=>
  int(2)
}
