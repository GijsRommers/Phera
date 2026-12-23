<?php
// `foreach` over references to the elements of a place.
class Box { public $s = [1, 2, 3]; public array $t = ['a' => 1, 'b' => 2]; public static $st = [[1], [2]]; public static array $typed = [5]; public $o; private $p = ['x' => ['y' => [1, 2]]]; public readonly array $ro; public function __construct() { $this->ro = [1]; }
    public function all() {
        foreach ($this->s as &$v) $v *= 2; unset($v);
        foreach ($this->t as $k => &$v) { $v = "$k$v"; } unset($v);
        foreach (self::$st as &$row) { $row[] = count($row); foreach ($row as &$cell) $cell++; unset($cell); } unset($row);
        foreach ($this->p['x']['y'] as &$v) $v .= '!'; unset($v);
        foreach (static::$typed as &$v) $v = [$v]; unset($v);
        return json_encode([$this->s, $this->t, self::$st, $this->p, self::$typed]);
    }
    public function readonly() { foreach ($this->ro as &$v) $v = 2; return $this->ro; }
}
class Magic { private $d = [1]; public function __get($n) { echo "get $n\n"; return $this->d; } }
class MagicRef { private $d = [1]; public function &__get($n) { echo "&get $n\n"; return $this->d; } public function d() { return $this->d; } }
class Hooked { public array $h { &get { echo "&get\n"; return $this->b; } } public $b = [7]; }
class Loud { public function __construct(public $name) {} public function __destruct() { echo "bye {$this->name}\n"; } }
function attempt(callable $do) { try { echo json_encode($do()), "\n"; } catch (Throwable $e) { echo get_class($e), ' ', $e->getMessage(), "\n"; } }
function values(array $a) { $copy = $a; foreach ($a as $k => &$v) { if ($k === 1) $v = 'one'; } $a[] = 'after'; $v = 'last'; $c = $a; $v = 'shared'; var_dump($a, $c); unset($v); return $copy; }
function modify() {
    $a = [1, 2, 3];
    foreach ($a as $k => &$v) { if ($k < 3) $a[] = $v * 10; if ($k === 1) unset($a[2]); echo $k, '=', $v, ' '; } unset($v); echo json_encode($a), "\n";
    foreach ($a as &$v) { echo $v, ' '; if ($v === 1) $a = ['new', 'array']; } unset($v); echo json_encode($a), "\n";
    foreach ($a as $k => &$v) { unset($a[$k]); echo $v; } echo count($a), "$v\n"; unset($v);
    $m = ['x' => 1, 'y' => 2, 'z' => 3]; foreach ($m as $k => &$v) { if ($k === 'x') { unset($m['y']); $m['w'] = 4; } echo "$k$v "; } unset($v); echo json_encode($m), "\n";
    foreach ($m as &$v) { if ($v == 3) break; } $v = 'broken'; echo json_encode($m), "\n"; unset($v);
    foreach ($m as &$v) { foreach ($m as &$w) { $w = "$w$v"; if (strlen($w) > 8) continue 2; } } unset($v, $w); echo json_encode($m), "\n";
    foreach ($m as $k => &$v) { $m = null; echo "once "; } var_dump($m, $v); unset($v);
    $l = [[1, 2], [3, 4]]; foreach ($l as [&$x, $y]) { $x += $y; } unset($x); echo json_encode($l), "\n";
    foreach ($l as &$pair) [$pair[0], $pair[1]] = [$pair[1], $pair[0]]; unset($pair); echo json_encode($l), "\n";
    foreach ($l as $l[0][] => &$v) { echo json_encode($v); } unset($v); echo json_encode($l), "\n";
    foreach ($l as &$l2['in']) { $l2['in'] = 1; } echo json_encode([$l, $l2]), "\n";
}
function early() { $a = [1, 2]; foreach ($a as &$v) { foreach ($a as &$w) { if ($w == 2) return [$a, $v]; } } }
function thrown() { $a = [1, 2]; try { foreach ($a as &$v) { if ($v == 2) throw new Exception('mid'); $v = 9; } } catch (Exception $e) { echo $e->getMessage(); } finally { $a[] = 3; } return $a; }
function gen(array &$a) { foreach ($a as $k => &$v) { $got = yield $k => $v; $v = $got ?? $v; } }
function &refgen(array &$a) { foreach ($a as $k => &$v) yield $k => $v; }
function none() { foreach ([] as &$v) echo 'never'; $e = []; foreach ($e as &$v) echo 'never'; var_dump(isset($v)); foreach ([1, 2] as &$v) $v++; echo $v, "\n"; }
function bad() { foreach ($undefined as &$v) echo 'x'; $n = null; foreach ($n as &$v) echo 'x'; $s = 'str'; foreach ($s as $k => &$v) echo 'x'; $a = ['k' => 1]; foreach ($a['none'] as &$v) echo 'x'; foreach ($a['k'] as &$v) echo 'x'; var_dump($a, isset($undefined)); }
function objects() { $o = new Box; $o->o = 1; foreach ($o as $k => &$v) if (is_int($v)) $v = 5; echo $o->o, "\n"; $it = new ArrayIterator([1]); foreach ($it as &$v) echo 'x'; }
function typedElement(Box $b) { foreach ($b->t as &$v) { $v = 'in'; $c = clone $b; $d = $b->t; } $v = 'out'; var_dump($b->t, $c->t, $d); $b->t = ['fresh']; echo $v, "\n"; unset($v); return $b->t; }
function loud() { $a = [new Loud('a'), new Loud('b')]; foreach ($a as &$v) { $v = null; echo "next\n"; } unset($v); $b = [new Loud('c')]; foreach ($b as &$v) { $b = 1; echo "in\n"; } echo "loop over\n"; unset($v); echo "end\n"; }
for ($i = 0; $i < 5; $i++) {
    if ($i === 3) $alive = new Loud('alive');
    $b = new Box; echo $b->all(), $b->all(), "\n";
    attempt(fn() => $b->readonly());
    echo json_encode(values([0, 1, 2])), "\n";
    modify();
    echo json_encode([early(), thrown()]), "\n";
    $g = ['a' => 1, 'b' => 2]; $run = gen($g); echo $run->current(); $run->send('sent'); echo $run->key(); $run->send('two'); echo json_encode($g), "\n";
    foreach (refgen($g) as &$v) $v = "<$v>"; unset($v); echo json_encode($g), "\n";
    none();
    set_error_handler(function ($l, $m) { echo "[$l] $m\n"; return true; }); bad(); restore_error_handler();
    attempt(function () { objects(); });
    echo json_encode(typedElement(new Box)), "\n";
    loud();
    $m = new Magic; set_error_handler(function ($l, $m) { echo "[$l] $m\n"; return true; }); foreach ($m->list as &$v) $v = 2; unset($v); restore_error_handler();
    $m = new MagicRef; foreach ($m->list as &$v) $v = 2; unset($v); echo json_encode($m->d()), "\n";
    $h = new Hooked; attempt(function () use ($h) { foreach ($h->h as &$v) $v = 8; return $h->b; });
}
$alive = null;
foreach ($top = [1, 2] as $k => $v) {} $arr = [1, 2]; foreach ($arr as $k => &$val) $val += $k; $GLOBALS['arr'][] = 7; echo json_encode($arr), $val, "\n"; foreach ($arr as $val) echo $val; echo json_encode($arr), "\n";
