--TEST--
An object frees its dynamic properties before its declared ones, as PHP does
--FILE--
<?php
class D { function __construct(public string $name) {} function __destruct() { echo "free {$this->name}\n"; } }
#[AllowDynamicProperties]
class Holder {
    public $a = 1; public $b; public string $s = 'text'; public $c; public float $f = 1.5; public $d;
    function __construct(string $p) { $this->b = new D("$p.b"); $this->c = [new D("$p.c0"), 'x', [new D("$p.c1")]]; $this->d = new D("$p.d"); }
}
function chain(int $n) { $head = null; for ($i = 0; $i < $n; $i++) { $h = new Holder("n$i"); $h->next = $head; $h->tag = "t$i"; $h->num = $i; $head = $h; } return $head; }
echo "single\n"; $h = new Holder('one'); $h->dyn1 = new D('one.dyn1'); $h->dyn2 = 5; $h->dyn3 = new D('one.dyn3'); unset($h);
echo "chain\n"; $c = chain(3); unset($c);
echo "nested in array\n"; $list = [new Holder('l0'), 'str', 3, new Holder('l1')]; $list = null;
echo "deep\n"; $deep = null; for ($i = 0; $i < 5000; $i++) { $o = new stdClass; $o->next = $deep; $o->i = $i; $o->s = "s$i"; $deep = $o; } unset($deep, $o);
echo "done\n";
--EXPECT--
single
free one.dyn1
free one.dyn3
free one.b
free one.c0
free one.c1
free one.d
chain
free n0.b
free n0.c0
free n0.c1
free n0.d
free n1.b
free n1.c0
free n1.c1
free n1.d
free n2.b
free n2.c0
free n2.c1
free n2.d
nested in array
free l0.b
free l0.c0
free l0.c1
free l0.d
free l1.b
free l1.c0
free l1.c1
free l1.d
deep
done
