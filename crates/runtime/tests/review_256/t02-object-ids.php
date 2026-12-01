<?php
require __DIR__ . '/driver.php';

class N { public $x; function __construct($x) { $this->x = $x; } }
class R {
    public $id; static $keep = [];
    function __construct($i) { $this->id = $i; }
    function __destruct() { if ($this->id % 2 == 0) { R::$keep[] = $this; } }
}
class Nest { function __destruct() { $t = new N(1); $u = new N(2); echo spl_object_id($t), '/', spl_object_id($u), "\n"; } }
class Cyc { public $self; public $n; function __construct($n) { $this->n = $n; $this->self = $this; } function __destruct() { echo "c", $this->n, "\n"; } }

t('id-reuse', function (int $n) {
    $out = [];
    for ($i = 0; $i < $n; $i++) {
        $a = new N($i); $b = new N($i);
        $out[] = spl_object_id($a) . ':' . spl_object_id($b);
        $a = null; $c = new N($i); $out[] = spl_object_id($c);
        $b = null; $c = null; $d = new N(1); $e = new N(2); $out[] = spl_object_id($d) . '+' . spl_object_id($e);
    }
    return md5(implode(',', $out)) . ' ' . $out[0] . ' ' . $out[count($out) - 1];
});
t('weak-reference', function (int $n) {
    $alive = 0;
    for ($i = 0; $i < $n; $i++) {
        $o = new N($i); $w = WeakReference::create($o); $o = null;
        if ($w->get() !== null) { $alive++; }
        $p = new N($i + 1);
        if ($w->get() !== null) { $alive += 100; }
    }
    return $alive;
});
t('weak-map', function (int $n) {
    $m = new WeakMap; $keep = [];
    for ($i = 0; $i < $n; $i++) { $o = new N($i); $m[$o] = $i; if ($i % 3 == 0) { $keep[] = $o; } }
    $o = null;
    return count($m) . ':' . count($keep);
});
t('resurrect-in-destructor', function (int $n) {
    R::$keep = [];
    for ($i = 0; $i < $n; $i++) { $o = new R($i); $o = null; $p = new R($i + 100001); $p->id = -1 - $i; $p = null; $q = new N($i); }
    $ids = []; $seen = [];
    foreach (R::$keep as $r) { $ids[] = $r->id; $seen[spl_object_id($r)] = true; }
    return md5(implode(',', $ids)) . ' ' . count($ids) . ' ' . count($seen);
});
t('objects-made-in-destructor', function (int $n) {
    for ($i = 0; $i < $n; $i++) { $o = new Nest; $o = null; $p = new N($i); echo spl_object_id($p), "\n"; }
    return 0;
}, [1, 3, 300]);
t('object-storage', function (int $n) {
    $s = new SplObjectStorage; $h = [];
    for ($i = 0; $i < $n; $i++) { $o = new N($i); if ($i % 4 == 0) { $s[$o] = $i; } $h[spl_object_hash($o)] = 1; }
    return count($s) . ':' . count($h);
});
t('cycles', function (int $n) {
    for ($i = 0; $i < $n; $i++) { $o = new Cyc($i); $o = null; $p = new N($i); }
    echo "collect ", gc_collect_cycles(), "\n";
    $z = new N(0);
    return spl_object_id($z) > 0;
}, [1, 3, 300]);
echo "done\n";
