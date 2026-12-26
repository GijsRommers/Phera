--TEST--
A number written to a property that holds something else
--FILE--
<?php
// Prints what `$body` writes on the first round, and how many of 300 rounds wrote it.
function rounds(callable $body) {
    $same = 0;
    for ($i = 0; $i < 300; $i++) {
        ob_start();
        try { $body(); } catch (Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' on line ', $e->getLine(), "\n", $e->getTraceAsString(), "\n"; }
        $text = ob_get_clean();
        $first ??= $text;
        $same += $text === $first;
    }
    echo $first, "-- $same\n";
}

class A { public $u; public int|string $m = 's'; public ?float $f = null; public $list = [1, 2]; public $same = 1;
    function go($i) { $this->u = $i; $this->u = $i + 0.5; $this->u = $i; $this->m = $i; $this->f = $i; $this->f = null; $this->f = 1.5; $this->list = $i; $this->list = [$i]; $this->list = 2.5; }
    function set($u, $f) { $this->u = $u; $this->f = $f; } function drop() { unset($this->u, $this->f); } }
class M extends A { function __set($n, $v) { echo "set $n\n"; } }
rounds(function () { $o = new A; $o->go(3); var_dump($o); $o->go('7'); var_dump($o); });
rounds(function () { $o = new A; $r = &$o->u; $s = &$o->f; $o->set(5, 6); var_dump($r, $s); $c = clone $o; $c->set(7, 8.5); var_dump($r, $s); });
rounds(function () { $o = new A; $o->drop(); $o->set(5, 6); var_dump($o); $o = new M; $o->drop(); $o->set(5, 6); var_dump($o); });
function snapshots() { $o = new A; $out = ''; for ($i = 0; $i < 6; $i++) { $o->u = $i % 2 ? null : $i; $o->same = $i % 3 ? 1.5 : $i; $all = get_object_vars($o); $out .= json_encode([$all, (array) $o]) . "\n"; $all['u'] = 'changed'; } return $out; }
rounds(function () { echo snapshots(); });
--EXPECT--
object(A)#2 (5) {
  ["u"]=>
  int(3)
  ["m"]=>
  int(3)
  ["f"]=>
  float(1.5)
  ["list"]=>
  float(2.5)
  ["same"]=>
  int(1)
}
object(A)#2 (5) {
  ["u"]=>
  string(1) "7"
  ["m"]=>
  string(1) "7"
  ["f"]=>
  float(1.5)
  ["list"]=>
  float(2.5)
  ["same"]=>
  int(1)
}
-- 300
int(5)
float(6)
int(7)
float(8.5)
-- 300
object(A)#2 (5) {
  ["u"]=>
  int(5)
  ["m"]=>
  string(1) "s"
  ["f"]=>
  float(6)
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["same"]=>
  int(1)
}
set u
set f
object(M)#3 (3) {
  ["m"]=>
  string(1) "s"
  ["f"]=>
  uninitialized(?float)
  ["list"]=>
  array(2) {
    [0]=>
    int(1)
    [1]=>
    int(2)
  }
  ["same"]=>
  int(1)
}
-- 150
[{"u":0,"m":"s","f":null,"list":[1,2],"same":0},{"u":0,"m":"s","f":null,"list":[1,2],"same":0}]
[{"u":null,"m":"s","f":null,"list":[1,2],"same":1.5},{"u":null,"m":"s","f":null,"list":[1,2],"same":1.5}]
[{"u":2,"m":"s","f":null,"list":[1,2],"same":1.5},{"u":2,"m":"s","f":null,"list":[1,2],"same":1.5}]
[{"u":null,"m":"s","f":null,"list":[1,2],"same":3},{"u":null,"m":"s","f":null,"list":[1,2],"same":3}]
[{"u":4,"m":"s","f":null,"list":[1,2],"same":1.5},{"u":4,"m":"s","f":null,"list":[1,2],"same":1.5}]
[{"u":null,"m":"s","f":null,"list":[1,2],"same":1.5},{"u":null,"m":"s","f":null,"list":[1,2],"same":1.5}]
-- 300
