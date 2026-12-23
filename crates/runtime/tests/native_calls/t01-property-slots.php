<?php
// Raw and hooked reads and writes through ReflectionProperty.
interface HasName {} interface Counts {}
class Base implements HasName { public int $id = 0; }
class Child extends Base implements Counts {}
class Other {}
class Holder {
    public ?Base $base = null { set { echo "set base\n"; $this->base = $value; } }
    public string $name = 'n' { get { echo "get name\n"; return strtoupper($this->name); } }
    public string $both = 'b' { get => $this->both . '!'; set(string|int $v) { echo "set both\n"; $this->both = (string) $v; } }
    public int $virtual { get => 5; }
    public int $writeOnly { set { echo "write only\n"; } }
    public HasName&Counts $inter;
    public (HasName&Counts)|null $dnf = null;
    public self|int $self = 1;
    public Base|Other|string $union = 'x';
    public readonly Base $once;
    public readonly int $number;
    public private(set) int $asym = 1;
    public float $float = 1.5;
    public $plain = 'p';
    public ?object $any = null;
    protected iterable $list = [];
    public ?\Countable $countable = null;
}
class Sub extends Holder { public string $name = 'sub'; }
class Magic {
    public int $a = 1; public ?Base $b = null;
    public function __get($n) { echo "__get $n\n"; return 9; }
    public function __set($n, $v) { echo "__set $n\n"; }
    public function __isset($n) { echo "__isset $n\n"; return true; }
}
function show($v) { if (is_object($v)) return get_class($v); return json_encode($v); }
function attempt(string $label, callable $f): void {
    try { echo $label, ': ', show($f()), "\n"; }
    catch (Throwable $e) { echo $label, ': ', get_class($e), ': ', $e->getMessage(), ' @', $e->getLine(), "\n"; }
}
$values = ['null' => null, 'int' => 7, 'str' => 's', 'numeric' => '12', 'float' => 2.5, 'true' => true, 'arr' => [1],
    'base' => new Base, 'child' => new Child, 'other' => new Other, 'holder' => new Holder, 'ao' => new ArrayObject([1])];
foreach ([Holder::class, Sub::class] as $target) {
    foreach ((new ReflectionClass(Holder::class))->getProperties() as $p) {
        echo "== $target $p->name\n";
        foreach ($values as $k => $v) {
            foreach (['setRawValue', 'setRawValueWithoutLazyInitialization', 'setValue'] as $m) {
                $o = new $target;
                for ($i = 0; $i < 2; $i++) {
                    attempt("$m $k", function () use ($p, $m, $o, $v) { $p->$m($o, $v); return $p->isInitialized($o); });
                }
                if ($m === 'setValue' || $m === 'setRawValue') {
                    attempt('raw', fn() => $p->getRawValue($o));
                    attempt('value', fn() => $p->getValue($o));
                }
            }
        }
    }
}
echo "== direct sites\n";
$h = new Holder;
$base = new ReflectionProperty(Holder::class, 'base');
$name = new ReflectionProperty(Holder::class, 'name');
$both = new ReflectionProperty(Holder::class, 'both');
$inter = new ReflectionProperty(Holder::class, 'inter');
for ($i = 0; $i < 3; $i++) {
    $c = new Child; $c->id = $i;
    $base->setRawValue($h, $c); echo $base->getRawValue($h)->id, $base->getValue($h)->id, "\n";
    $base->setValue($h, $c);
    $name->setRawValue($h, "v$i"); echo $name->getRawValue($h), $name->getValue($h), "\n";
    $both->setRawValue($h, "w$i"); echo $both->getRawValue($h), $both->getValue($h), "\n";
    $both->setValue($h, $i); echo $both->getRawValue($h), "\n";
    $inter->setRawValue($h, $c); var_dump($inter->isInitialized($h), $inter->getValue($h) === $c);
    try { $inter->setRawValue($h, new Base); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
}
echo "== readonly\n";
$once = new ReflectionProperty(Holder::class, 'once'); $number = new ReflectionProperty(Holder::class, 'number');
for ($i = 0; $i < 2; $i++) {
    $h = new Holder; $c = new Child;
    $once->setRawValue($h, $c); var_dump($h->once === $c);
    try { $once->setRawValue($h, new Base); } catch (Error $e) { echo $e->getMessage(), "\n"; }
    var_dump($h->once === $c);
    try { $number->setValue($h, 'x'); } catch (Error $e) { echo $e->getMessage(), "\n"; }
    $number->setValue($h, 4); var_dump($h->number);
    try { $h->number = 5; } catch (Error $e) { echo $e->getMessage(), "\n"; }
    $copy = clone $h; var_dump($copy->number);
    try { $number->setValue($copy, 6); } catch (Error $e) { echo $e->getMessage(), "\n"; }
}
echo "== references\n";
$plain = new ReflectionProperty(Holder::class, 'plain'); $any = new ReflectionProperty(Holder::class, 'any'); $union = new ReflectionProperty(Holder::class, 'union');
$h = new Holder; $r = &$h->plain; $s = &$h->any; $t = &$h->union;
$plain->setRawValue($h, [1, 2]); var_dump($r); $any->setRawValue($h, new Other); echo get_class($s), "\n";
$union->setValue($h, new Child); echo get_class($t), "\n"; try { $t = 1.5; var_dump($t); $t = []; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
$val = 'by ref'; $rv = &$val; $plain->setRawValue($h, $rv); $rv = 'changed'; var_dump($r, $h->plain);
echo "== magic\n";
$a = new ReflectionProperty(Magic::class, 'a'); $b = new ReflectionProperty(Magic::class, 'b');
$m = new Magic; unset($m->a, $m->b);
for ($i = 0; $i < 2; $i++) {
    // Known difference, not covered: Phera reads and writes an unset property
    // of such a class without asking `__get()` and `__set()`.
    attempt('init', fn() => $a->isInitialized($m)); $m->a; $m->b = new Base; var_dump(array_keys(get_object_vars($m)));
}
echo "== destructors\n";
class D { function __construct(public $n) {} function __destruct() { echo "~$this->n\n"; } }
class HasD { public ?D $d = null { set { $this->d = $value; } } }
$d = new ReflectionProperty(HasD::class, 'd'); $h = new HasD;
for ($i = 0; $i < 3; $i++) { $d->setRawValue($h, new D($i)); echo "after $i\n"; }
$d->setRawValue($h, null); echo "done\n";
echo "== lazy\n";
$lazy = new ReflectionProperty(Holder::class, 'base'); $rc = new ReflectionClass(Holder::class);
$g = $rc->newLazyGhost(function ($o) { echo "init\n"; });
$lazy->setRawValueWithoutLazyInitialization($g, new Child); var_dump($rc->isUninitializedLazyObject($g)); echo get_class($lazy->getRawValue($g)), "\n";
$g = $rc->newLazyGhost(function ($o) { echo "init\n"; }); $lazy->setRawValue($g, new Child); echo get_class($g->base), "\n";
$x = $rc->newLazyProxy(function ($o) { echo "proxy\n"; return new Holder; }); $lazy->setRawValue($x, new Child); echo get_class($x->base), "\n";
echo "== aliases and later classes\n";
class_alias('Child', 'Kid'); class K { public ?Kid $k = null; public ?Later $l = null; }
$k = new ReflectionProperty('K', 'k'); $l = new ReflectionProperty('K', 'l'); $o = new K;
$k->setValue($o, new Child); echo get_class($k->getValue($o)), "\n";
if (true) { class Later {} } $l->setValue($o, new Later); echo get_class($o->l), "\n";
trait T { public ?self $self = null; } class T1 { use T; } class T2 { use T; }
$p1 = new ReflectionProperty('T1', 'self'); $o = new T1; $p1->setValue($o, $o); var_dump($o->self === $o);
try { $p1->setValue(new T1, new T2); } catch (TypeError) { echo "trait self\n"; }
$o->self = null;
