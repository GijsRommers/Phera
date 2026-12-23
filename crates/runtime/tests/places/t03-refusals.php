<?php
// Places that are not plain storage: PHP code, an error or a warning answers.
set_error_handler(function ($level, $message) {
    echo "[$level] $message\n";
    return true;
});
function attempt(string $name, callable $do): void
{
    for ($i = 0; $i < 3; $i++) {
        try {
            echo $name, ': ', json_encode($do($i)), "\n";
        } catch (Throwable $e) {
            echo $name, ': ', get_class($e), ' ', $e->getMessage(), ' @', $e->getLine(), "\n";
        }
    }
}
function add(&$x, $v) { $x[] = $v; return $x; }
class Magic
{
    private $data = ['a' => [1]];
    public function __get($n) { echo "get $n\n"; return $this->data[$n] ?? null; }
    public function __set($n, $v) { echo "set $n\n"; $this->data[$n] = $v; }
    public function __isset($n) { echo "isset $n\n"; return true; }
    public function __unset($n) { echo "unset $n\n"; }
}
class MagicRef { public $gone = [1]; private $d = []; public function &__get($n) { echo "&get $n\n"; return $this->d[$n]; } }
class Hooked
{
    public array $both = [1] { get => [...$this->both, 'got']; set { echo "set\n"; $this->both = $value; } }
    public array $setOnly = [1] { set { echo "set only\n"; $this->setOnly = $value; } }
    public array $refGet { &get { echo "&get\n"; return $this->store; } }
    public $store = [1];
}
class Limits
{
    public readonly array $ro;
    public private(set) array $ps = [1];
    public array $none;
    public $null = null;
    public $string = 'abc';
    public $false = false;
    public int $int = 1;
    public $access;
    private $hidden = [1];
    protected static $prot = [1];
    public static array $later;
    public function __construct() { $this->ro = [1]; $this->access = new ArrayObject([[1]]); }
    public function inside() { $this->ps[] = 1; array_pop($this->ps); return add($this->ps, 2); }
    public function readonly() { return add($this->ro, 1); }
}
$m = new Magic;
attempt('magic push', function () use ($m) { $m->a[] = 1; return count($m->a); });
attempt('magic pop', fn() => array_pop($m->a));
attempt('magic unset', function () use ($m) { unset($m->a[0]); return 1; });
$r = new MagicRef;
unset($r->gone);
attempt('magic ref', function ($i) use ($r) { $r->gone[] = $i; array_push($r->x, $i); return add($r->gone, 'z'); });
$h = new Hooked;
attempt('hook push', function () use ($h) { $h->both[] = 1; return $h->both; });
attempt('hook pop', fn() => array_pop($h->both));
attempt('set-only read', fn($i) => [$h->setOnly, count($h->setOnly), $h->setOnly[0], isset($h->setOnly[5]), $h->setOnly = [$i]]);
attempt('set-only push', function () use ($h) { $h->setOnly[] = 1; return $h->setOnly; });
attempt('set-only pop', fn() => array_pop($h->setOnly));
attempt('ref get', function ($i) use ($h) { $h->refGet[] = $i; return add($h->refGet, 'r'); });
$l = new Limits;
attempt('readonly push', function () use ($l) { $l->ro[] = 1; return 1; });
attempt('readonly pop', fn() => array_pop($l->ro));
attempt('readonly inside', fn() => $l->readonly());
attempt('readonly unset', function () use ($l) { unset($l->ro[0]); return 1; });
attempt('private set push', function () use ($l) { $l->ps[] = 1; return 1; });
attempt('private set pop', fn() => array_pop($l->ps));
attempt('private set inside', fn() => $l->inside());
attempt('uninitialized pop', fn() => array_pop($l->none));
attempt('uninitialized add', function () { $x = new Limits; return add($x->none, 1); });
attempt('uninitialized push', function () { $x = new Limits; $x->none[] = 1; return $x->none; });
attempt('uninitialized unset', function () { $x = new Limits; unset($x->none[1]); return isset($x->none); });
attempt('null', function ($i) use ($l) { $l->null[] = $i; $c = $l->null; unset($l->null['q']); $l->null = null; unset($l->null['q']['r']); return $c; });
attempt('null pop', fn() => array_pop($l->null));
attempt('string', function () use ($l) { $l->string[] = 'x'; return 1; });
attempt('string offset', function ($i) use ($l) { $l->string[$i] = 'xy'; return $l->string; });
attempt('string ref', fn() => add($l->string[0], 1));
attempt('string unset', function () use ($l) { unset($l->string[0]); return 1; });
attempt('false', function () use ($l) { $l->false[] = 1; $c = $l->false; $l->false = false; unset($l->false[0]); return $c; });
attempt('int', function () use ($l) { $l->int[] = 1; return $l->int; });
attempt('int unset', function () use ($l) { unset($l->int[0]); return $l->int; });
attempt('ArrayAccess', function ($i) use ($l) { $l->access[] = $i; $l->access[0][] = $i; unset($l->access[1]); return [count($l->access), add($l->access[0], 'k')]; });
attempt('hidden', fn() => array_pop($l->hidden));
attempt('hidden push', function () use ($l) { $l->hidden[] = 1; return 1; });
attempt('static hidden', fn() => array_pop(Limits::$prot));
attempt('static later', fn() => array_pop(Limits::$later));
attempt('static later push', function ($i) { Limits::$later[] = $i; return Limits::$later; });
attempt('static none', fn() => array_pop(Limits::$missing));
attempt('undefined', function () { $x = new stdClass; add($x->list, 1); add($x->list, 2); $x->deep['a'][] = 1; unset($x->no[1]); return $x; });
attempt('undefined declared class', function () use ($l) { return add($l->undeclared, 1); });
attempt('overflow', function () { $x = new stdClass; $x->l = [PHP_INT_MAX => 1]; $x->l[] = 2; return 1; });
attempt('bad key', function () use ($l) { $l->null = ['a' => 1]; $l->null[[]] = 1; return 1; });
attempt('odd keys', function () { $x = new stdClass; $x->l = []; $x->l[1.5] = 'f'; $x->l[true] = 't'; $x->l[null] = 'n'; unset($x->l[1.7]); return $x->l; });
attempt('element of element', function () use ($l) { $l->null = ['a' => 1]; $l->null['a'][] = 2; return $l->null; });
attempt('unset below int', function () use ($l) { $l->null = ['a' => 1, 's' => 'str']; unset($l->null['a']['b']); unset($l->null['s']['b']); return $l->null; });
$lazy = (new ReflectionClass(Hooked::class))->newLazyGhost(function ($o) { echo "init\n"; });
attempt('lazy', function ($i) use ($lazy) { $lazy->store[] = $i; return array_pop($lazy->store); });
class Dates extends DateTime { public $tags = [1]; public array $typed = [1]; }
$d = new Dates('2020-01-01');
attempt('built-in parent', function ($i) use ($d) { $d->tags[] = $i; array_shift($d->tags); return [$d->tags, $d->typed]; });
attempt('ArrayObject parent', function ($i) { $x = new class extends ArrayObject { public $tags = [1]; }; $x->tags[] = $i; array_shift($x->tags); return $x->tags; });
