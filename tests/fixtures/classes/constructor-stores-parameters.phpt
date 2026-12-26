--TEST--
Constructors that only store their parameters, in every form of argument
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

class Classic { public $a; protected ?string $b; private $c; function __construct($a, ?string $b, $c) { $this->a = $a; $this->b = $b; $this->c = $c; } }
class Crossed { public $a = 1; public $z = 9; function __construct($b, $a) { $this->a = $b; } }
class Wide { function __construct(public int $a, public string $b, public ?array $c = null, public float $d = 1, public bool $e = false, private readonly int $f = 6, protected $g = 'g') {} }
class Outer { protected $p; private $h = 'outer'; function __construct($p, $h) { $this->p = $p; $this->h = $h; } function h() { return $this->h; } }
class Inner extends Outer { private $h = 'inner'; }
interface Logs {} class Log implements Logs {}
class Typed { function __construct(private readonly Logs $l, private readonly ?Log $m = null) {} }
class Loose { private Logs $l; function __construct(Log $l) { $this->l = $l; } }
class Cleared { public $a; function __construct($a) { unset($q); $this->a = $a; unset($a); } }
rounds(function () { var_dump(new Classic(1, null, [2]), new Classic(c: 1.5, a: 'x', b: 'y'), new Crossed([1], 2)); });
rounds(function () { var_dump(new Wide(1, 'b')); });
rounds(function () { var_dump(new Wide(1, 'b', [1], 2, true, 7, 8), new Wide(b: 'n', a: 3, g: [4])); });
rounds(function () { $o = new Inner(1, [2]); var_dump($o, $o->h()); });
rounds(function () { var_dump(new Typed(new Log), new Typed(new Log, new Log), new Typed(l: new Log, m: null), new Loose(new Log)); });
rounds(function () { var_dump(new Cleared([1])); });
rounds(function () { $v = [1]; $r = &$v; $o = new Crossed($r, 2); $r[] = 2; echo json_encode($o), "\n"; });
function many($n) { $t = 0; for ($i = 0; $i < $n; $i++) { $o = new Wide($i, "b$i", d: $i); $t += $o->a + strlen($o->b) + $o->d; $p = new Classic($i, 'x', $o); $t += $p->a; } return $t; }
var_dump(many(1000));
--EXPECT--
object(Classic)#2 (3) {
  ["a"]=>
  int(1)
  ["b":protected]=>
  NULL
  ["c":"Classic":private]=>
  array(1) {
    [0]=>
    int(2)
  }
}
object(Classic)#3 (3) {
  ["a"]=>
  string(1) "x"
  ["b":protected]=>
  string(1) "y"
  ["c":"Classic":private]=>
  float(1.5)
}
object(Crossed)#4 (2) {
  ["a"]=>
  array(1) {
    [0]=>
    int(1)
  }
  ["z"]=>
  int(9)
}
-- 150
object(Wide)#2 (7) {
  ["a"]=>
  int(1)
  ["b"]=>
  string(1) "b"
  ["c"]=>
  NULL
  ["d"]=>
  float(1)
  ["e"]=>
  bool(false)
  ["f":"Wide":private]=>
  int(6)
  ["g":protected]=>
  string(1) "g"
}
-- 300
object(Wide)#2 (7) {
  ["a"]=>
  int(1)
  ["b"]=>
  string(1) "b"
  ["c"]=>
  array(1) {
    [0]=>
    int(1)
  }
  ["d"]=>
  float(2)
  ["e"]=>
  bool(true)
  ["f":"Wide":private]=>
  int(7)
  ["g":protected]=>
  int(8)
}
object(Wide)#3 (7) {
  ["a"]=>
  int(3)
  ["b"]=>
  string(1) "n"
  ["c"]=>
  NULL
  ["d"]=>
  float(1)
  ["e"]=>
  bool(false)
  ["f":"Wide":private]=>
  int(6)
  ["g":protected]=>
  array(1) {
    [0]=>
    int(4)
  }
}
-- 150
object(Inner)#2 (3) {
  ["p":protected]=>
  int(1)
  ["h":"Outer":private]=>
  array(1) {
    [0]=>
    int(2)
  }
  ["h":"Inner":private]=>
  string(5) "inner"
}
array(1) {
  [0]=>
  int(2)
}
-- 300
object(Typed)#2 (2) {
  ["l":"Typed":private]=>
  object(Log)#3 (0) {
  }
  ["m":"Typed":private]=>
  NULL
}
object(Typed)#4 (2) {
  ["l":"Typed":private]=>
  object(Log)#5 (0) {
  }
  ["m":"Typed":private]=>
  object(Log)#6 (0) {
  }
}
object(Typed)#7 (2) {
  ["l":"Typed":private]=>
  object(Log)#8 (0) {
  }
  ["m":"Typed":private]=>
  NULL
}
object(Loose)#9 (1) {
  ["l":"Loose":private]=>
  object(Log)#10 (0) {
  }
}
-- 50
object(Cleared)#2 (1) {
  ["a"]=>
  array(1) {
    [0]=>
    int(1)
  }
}
-- 300
{"a":[1],"z":9}
-- 300
float(1502390)
