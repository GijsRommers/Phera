--TEST--
Statements on properties of $this leave no object behind and take none away
--FILE--
<?php
// Statements on properties of $this, whose objects have to end when PHP ends them.
class Loud { public $k = 5; function __construct(public string $n) {} function __destruct() { echo "~{$this->n} "; } }
class Counter {
    public int $n = 0; public $any = null; public array $items = []; public ?Loud $held = null; public $text = '';
    function __construct(public string $name) {}
    function __destruct() { echo "~{$this->name}:{$this->n} "; }
    function step($o) { $this->n++; $o->n = $this->n; $this->items[] = $o->n; return $o->n; }
    function sum($times, $o) {
        $local = new Loud('local');
        for ($i = 0; $i < $times; $i++) { $this->n += $i; $this->any = $this->n; $o->n = $this->n; $this->n = $o->n - 1; }
        return $this->n;
    }
    function hold($times) {
        for ($i = 0; $i < $times; $i++) { $this->held = new Loud("held$i"); $this->n++; $this->held = null; $this->n = $this->n + 1; }
        return $this->n;
    }
    function late($times) {
        for ($i = 0; $i < $times; $i++) { $this->n++; $x = $this->text; $this->text = $i; if ($i === $times - 2) { $this->n = PHP_INT_MAX; } }
        return $x;
    }
    function self($times) {
        for ($i = 0; $i < $times; $i++) { $t = $this; $this->n++; $t->any = $this->n; $t = $this->any; }
        return $t;
    }
    function many() { $this->n++; $a = $this->n; $this->n++; $b = $this->n; $this->n = ($a + $b) % 1000; $c = $this->n; return $a + $b + $c; }
    public $list = null;
    function counted($times) {
        $s = 0;
        for ($i = 0; $i < $times; $i++) { $this->n++; $s += count($this->list); $this->n++; }
        $this->list = null; echo "counted ";
        return $s;
    }
    function countedOf($o, $times) {
        $s = 0;
        for ($i = 0; $i < $times; $i++) { $this->n++; $s += count($o->list); $o->n = $this->n; }
        $o->list = null; echo "counted ";
        return $s;
    }
    function nested($d) { $this->n++; if ($d > 0) { $r = $this->nested($d - 1); $this->n--; return $r + $this->n; } return $this->n; }
}
class Magic {
    private $data = ['n' => 0];
    function __get($k) { return $this->data[$k]; }
    function __set($k, $v) { $this->data[$k] = $v; }
    function __destruct() { echo "~magic:{$this->data['n']} "; }
    function run($times) { for ($i = 0; $i < $times; $i++) { $this->n = $this->n + 1; $this->n += 2; } return $this->n; }
}
function drive($times) {
    $o = new Counter('other'); $c = new Counter('main'); $s = 0;
    for ($i = 0; $i < $times; $i++) { $s += $c->step($o); }
    for ($i = 0; $i < $times; $i++) { $s += $c->many(); }
    echo $s, ' ', count($c->items), ' ', $c->nested(20), "\n";
    echo (new Counter('temp'))->sum($times, $o), "\n";
    echo (new Counter('hold'))->hold(3), "\n";
    echo (new Counter('self'))->self($times), "\n";
    $c->list = [new Loud('listed')]; echo $c->counted($times), "\n";
    $o->list = [new Loud('other')]; echo $c->countedOf($o, $times), "\n";
    echo (new Magic)->run($times), "\n";
    $w = WeakReference::create($c); $c->sum($times, $o); $c = null; var_dump($w->get());
    try { $l = new Counter('late'); $l->late($times); } catch (TypeError $e) { echo get_class($e), ' ', $e->getMessage(), ' ', $e->getTrace()[0]['function'], "\n"; unset($e); }
    $l = null;
    echo "end\n";
}
drive(3); drive(300);
$r = 5; $c = new Counter('ref'); $c->any = &$r; echo $c->sum(100, new Counter('o')), " $r\n"; $c = null; echo "last\n";
// Temporaries that hold an object when the loop ends.
class Temporaries { public $h; public $n = 0;
 function a($t) { for ($i = 0; $i < $t; $i++) { if (!$this->h) { $this->n++; } $this->n++; } $this->h = null; echo "a "; return $this->n; }
 function b($o, $t) { for ($i = 0; $i < $t; $i++) { if ($o->h === null) { $this->n++; } } $o->h = null; echo "b "; return $this->n; }
 function c($o, $t) { for ($i = 0; $i < $t; $i++) { $this->n += $o->h ? 1 : 0; } $o->h = null; echo "c "; return $this->n; }
 function d($o, $t) { for ($i = 0; $i < $t; $i++) { $x = $o->h ?? 1; $x = 1; } $o->h = null; echo "d "; return $this->n; }
 function e($o, $t) { for ($i = 0; $i < $t; $i++) { $o->h; $this->n++; } $o->h = null; echo "e "; return $this->n; }
 function f($o, $t) { for ($i = 0; $i < $t; $i++) { $this->n += $o->h->k; $this->n++; } $o->h = null; echo "f "; return $this->n; }
 function g($o, $t) { for ($i = 0; $i < $t; $i++) { $b = !$o->h; $this->n++; } $o->h = null; echo "g "; return $this->n; }
}
$c = new Temporaries; $o = new Temporaries;
foreach ([1, 200] as $t) { $c->h = new Loud('own'); $c->a($t); foreach (['b', 'c', 'd', 'e', 'f', 'g'] as $m) { $o->h = new Loud($m); echo $c->$m($o, $t), "\n"; } }
?>
--EXPECT--
156 3 1176
~local ~temp:0 0
~held0 ~held1 ~held2 ~hold:6 6
~self:3 3
~listed counted 3
~other counted 3
~magic:9 9
~local ~main:55 NULL
TypeError Cannot increment property Counter::$n of type int past its maximal value late
~late:9223372036854775807 end
~other:56 489850 300 19656
~local ~temp:44550 44550
~held0 ~held1 ~held2 ~hold:6 6
~self:300 300
~listed counted 300
~other counted 300
~magic:900 900
~local ~main:46376 NULL
TypeError Cannot increment property Counter::$n of type int past its maximal value late
~late:9223372036854775807 end
~other:46377 ~o:4851 ~local 4850 4851
~ref:4850 last
~own a ~b b 1
~c c 2
~d d 2
~e e 3
~f f 9
~g g 10
~own a ~b b 210
~c c 410
~d d 410
~e e 610
~f f 1810
~g g 2010
