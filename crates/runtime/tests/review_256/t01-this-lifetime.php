<?php
require __DIR__ . '/driver.php';

class Holder { public $o; }
class A {
    public $v = 0;
    function __construct($v) { $this->v = $v; }
    function __destruct() { echo "D", $this->v, "\n"; }
    function kill(Holder $h) { $h->o = null; echo "in", $this->v, "\n"; return $this->v; }
    function get() { return $this->v; }
    function replace(Holder $h) { $h->o = new A($this->v + 1000); echo "replaced\n"; return $this->v; }
    function chain(Holder $h) { $h->o = null; return $this->inner(); }
    function inner() { echo "inner", $this->v, "\n"; return $this->v + 1; }
    function self() { return $this; }
}

t('kill-own-reference', function (int $n) {
    $h = new Holder; $s = 0;
    for ($i = 0; $i < $n; $i++) { $h->o = new A($i); $s += $h->o->kill($h); echo "after\n"; }
    return $s;
});
t('temporary-receiver', function (int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += (new A($i))->get(); echo "t\n"; }
    return $s;
});
t('replace-receiver', function (int $n) {
    $h = new Holder; $h->o = new A(0); $s = 0;
    for ($i = 0; $i < $n; $i++) { $s += $h->o->replace($h); echo "a\n"; }
    return $s;
});
t('reassign-local', function (int $n) {
    $s = 0;
    for ($i = 0; $i < $n; $i++) { $o = new A($i); $s += $o->get(); }
    echo "endloop\n";
    return $s;
});
t('nested-call-after-kill', function (int $n) {
    $h = new Holder; $s = 0;
    for ($i = 0; $i < $n; $i++) { $h->o = new A($i); $s += $h->o->chain($h); echo "after\n"; }
    return $s;
});
t('returned-this-outlives', function (int $n) {
    $s = 0; $keep = null;
    for ($i = 0; $i < $n; $i++) { $keep = (new A($i))->self(); $s += $keep->v; echo "k\n"; }
    echo "end\n";
    return $s;
});
t('destruct-order-at-return', function (int $n) {
    $list = [];
    for ($i = 0; $i < $n; $i++) { $list[] = new A($i); $x = new A(-$i - 1); }
    echo "returning\n";
    return count($list);
}, [1, 3, 300]);
echo "done\n";
