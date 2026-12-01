<?php
require __DIR__ . '/driver.php';

class Holder { public $o; public $o2; }
class Reg { static $cur; }
class A {
    public $v = 0;
    function __construct($v) { $this->v = $v; }
    function __destruct() { echo "D", $this->v, "\n"; }
    function killRef(&$x) { $x = null; echo "in", $this->v, "\n"; return $this->v; }
    function killGlobal() { $GLOBALS['go'] = null; echo "in", $this->v, "\n"; return $this->v; }
    function killStatic() { Reg::$cur = null; echo "in", $this->v, "\n"; return $this->v; }
    function killArray(array &$a) { $a = []; echo "in", $this->v, "\n"; return $this->v; }
    function susp(Holder $h) { Fiber::suspend($this->v); echo "resumed", $this->v, "\n"; return $this->v; }
    function stash(Holder $h) { $h->o2 = $this; $h->o = null; return $this->v; }
    function closure(Holder $h) { $h->o = null; return fn() => $this->v; }
    function thrower(Holder $h) { $h->o = null; throw new LogicException('t' . $this->v); }
    function gen(Holder $h) { $h->o = null; yield $this->v; echo "gen-after\n"; yield $this->v + 1; }
}
class Outer { public $inner; public $list = []; function __construct($i) { $this->inner = new A($i); $this->list[] = new A($i + 500000); } }
#[AllowDynamicProperties] class Dyn { public $p = 1; public int $t = 2; public readonly int $ro; public $arr = []; function __construct(?int $ro = null) { if ($ro !== null) { $this->ro = $ro; } } }

t('receiver-killed-by-reference', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new A($i); $r = &$o; $s += $o->killRef($r); echo "after\n"; } return $s; });
t('receiver-killed-by-own-reference', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $o = new A($i); $s += $o->killRef($o); echo "after\n"; } return $s; });
t('receiver-killed-in-array', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $a = [new A($i)]; $s += $a[0]->killArray($a); echo "after\n"; } return $s; });
t('receiver-killed-global', function (int $n) { global $go; $s = 0; for ($i = 0; $i < $n; $i++) { $go = new A($i); $s += $go->killGlobal(); echo "after\n"; } return $s; });
t('receiver-killed-static', function (int $n) { $s = 0; for ($i = 0; $i < $n; $i++) { Reg::$cur = new A($i); $s += Reg::$cur->killStatic(); echo "after\n"; } return $s; });
t('fiber-suspend-in-method', function (int $n) {
    $h = new Holder;
    $f = new Fiber(function () use ($h, $n) { $s = 0; for ($i = 0; $i < $n; $i++) { $h->o = new A($i); $s += $h->o->susp($h); echo "back\n"; } return $s; });
    $x = $f->start();
    while (!$f->isTerminated()) { $h->o = null; echo "main-cleared\n"; $x = $f->resume(); }
    return $f->getReturn();
});
t('this-stashed', function (int $n) { $h = new Holder; $s = 0; for ($i = 0; $i < $n; $i++) { $h->o = new A($i); $s += $h->o->stash($h); echo "after\n"; } return $s + $h->o2->v; });
t('this-in-closure', function (int $n) { $h = new Holder; $s = 0; for ($i = 0; $i < $n; $i++) { $h->o = new A($i); $f = $h->o->closure($h); echo "made\n"; $s += $f(); $f = null; echo "freed\n"; } return $s; });
t('this-in-thrower', function (int $n) { $h = new Holder; $s = 0; for ($i = 0; $i < $n; $i++) { $h->o = new A($i); try { $h->o->thrower($h); } catch (LogicException $e) { echo "caught\n"; $s += strlen($e->getMessage()); } $e = null; echo "after\n"; } return $s; });
t('this-in-generator', function (int $n) { $h = new Holder; $s = 0; for ($i = 0; $i < $n; $i++) { $h->o = new A($i); foreach ($h->o->gen($h) as $v) { $s += $v; echo "y\n"; } echo "after\n"; } return $s; });
t('inner-destructors', function (int $n) { for ($i = 0; $i < $n; $i++) { $o = new Outer($i); $o = null; echo "x\n"; $p = new Outer($i + 1000); } echo "end\n"; return 1; }, [1, 3, 300]);
t('recycled-state-is-fresh', function (int $n) {
    $log = [];
    for ($i = 0; $i < $n; $i++) {
        $o = new Dyn($i % 2 ? $i : null);
        $log[] = json_encode(get_object_vars($o));
        $o->extra = $i; $o->p = 'changed'; $o->arr[] = $i; unset($o->t);
        if ($i % 3 == 0) { unset($o->p); }
        $o = null;
    }
    $o = new Dyn;
    try { $x = $o->ro; } catch (Error $e) { $log[] = $e->getMessage(); }
    return md5(implode('|', $log)) . ' ' . $log[count($log) - 2] . ' ' . $log[count($log) - 1];
});
t('recycled-mixed-classes', function (int $n) {
    $ids = [];
    for ($i = 0; $i < $n; $i++) {
        $a = new Dyn; $b = new Holder; $c = new Dyn; $a = null; $b = null;
        $d = new Holder; $e = new Dyn; $f = new stdClass; $ids[] = spl_object_id($d) . '.' . spl_object_id($e) . '.' . spl_object_id($f) . '.' . spl_object_id($c);
        $c = null; $d = null; $e = null; $f = null;
    }
    return md5(implode(',', $ids)) . ' ' . $ids[count($ids) - 1];
});
t('get-objects-while-parked', function (int $n) {
    $w = [];
    for ($i = 0; $i < $n; $i++) { $o = new Dyn; $w[] = WeakReference::create($o); $o = null; $p = new Dyn; $q = new Dyn; $p = null; }
    $alive = 0; foreach ($w as $r) { if ($r->get() !== null) { $alive++; } }
    return $alive;
});
echo "done\n";
