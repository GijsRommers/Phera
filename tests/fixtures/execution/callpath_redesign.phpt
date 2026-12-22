--TEST--
Call path and property read fast paths preserve PHP 8.5 edge cases
--FILE--
<?php
// 1. References (by-ref args, ref in property slot, ref in caller arg, ref return)
class RefBox {
    public $val = 10;
    public function read() { return $this->val; }
    public function add(int $a, int $b): int { return $a + $b; }
    public function bump(int &$x, int $d = 1): int { $x += $d; return $x; }
    public function &getRef() { return $this->val; }
}
$rb = new RefBox();
$r =& $rb->val;
$r = 42;
echo "ref_prop:", $rb->val, ":", $rb->read(), "\n";
$x = 5; $rx =& $x;
echo "ref_arg:", $rb->add($rx, 3), ":", $rb->bump($x, 4), ":", $x, "\n";
$gr =& $rb->getRef();
$gr = 99;
echo "ref_ret:", $rb->val, "\n";

// 2. Default and named arguments
class Calc {
    public function combine(int $a, int $b = 10, int $c = 100): int {
        return $a + $b * 2 + $c * 3;
    }
}
$c = new Calc();
echo "defaults:", $c->combine(1), ":", $c->combine(1, 2), ":", $c->combine(1, 2, 3), "\n";
echo "named:", $c->combine(c: 2, a: 5), ":", $c->combine(5, c: 1), "\n";

// 3. Type coercion (weak mode) and TypeError
class Coercer {
    public function sum(int $a, float $b): float { return $a + $b; }
    public function strLen(string $s): int { return strlen($s); }
}
$co = new Coercer();
for ($i = 0; $i < 3; $i++) {
    echo "weak:", $co->sum("7", "2.5"), ":", $co->strLen(1234), "\n";
}
try { $co->sum([], 1.0); } catch (TypeError $e) { echo "typeerr:", get_class($e), "\n"; }

// 4. Property hooks (get / set)
class Hooked {
    private int $backing = 1;
    public int $prop {
        get => $this->backing * 10;
        set(int $v) { $this->backing = $v + 1; }
    }
    public function readHook(): int { return $this->prop; }
}
$h = new Hooked();
for ($i = 0; $i < 2; $i++) {
    echo "hook:", $h->prop, ":", $h->readHook(), "\n";
    $h->prop = 4 + $i;
}
echo "hook_end:", $h->prop, "\n";

// 5. __get and __call (including polymorphic site transitions)
class PlainItem {
    public int $x = 7;
    public function ping(int $v): int { return $this->x + $v; }
}
class MagicItem {
    private array $data = ['x' => 70];
    public function __get(string $k) { return ($this->data[$k] ?? 0) + 1; }
    public function __call(string $m, array $args) { return "$m:" . implode(',', $args); }
}
function probeItem($o, int $v) {
    return $o->x . "|" . $o->ping($v);
}
$pi = new PlainItem();
$mi = new MagicItem();
echo "magic:", probeItem($pi, 2), " / ", probeItem($mi, 2), " / ", probeItem($pi, 3), " / ", probeItem($mi, 3), "\n";

// 6. Lazy objects (ghost + proxy)
class LazyTarget {
    public int $n = 1;
    public function val(): int { return $this->n; }
    public function add(int $a, int $b): int { return $this->n + $a + $b; }
}
$rc = new ReflectionClass(LazyTarget::class);
$ghost = $rc->newLazyGhost(function (LazyTarget $obj) {
    echo "init_ghost\n";
    $obj->n = 55;
});
$real = new LazyTarget();
$real->n = 10;
function readTarget(LazyTarget $t): int { return $t->n; }
function callTarget(LazyTarget $t): int { return $t->add(2, 3); }
echo "lazy_pre:", readTarget($real), ":", callTarget($real), "\n";
echo "lazy_ghost:", readTarget($ghost), ":", callTarget($ghost), "\n";
$proxy = $rc->newLazyProxy(function () {
    echo "init_proxy\n";
    $t = new LazyTarget();
    $t->n = 88;
    return $t;
});
echo "lazy_proxy:", callTarget($proxy), ":", readTarget($proxy), "\n";

// 7. Uninitialized and readonly properties
class StrictProps {
    public int $uninit;
    public readonly int $ro;
    public function readUninit(): int { return $this->uninit; }
    public function setRo(int $v): void { $this->ro = $v; }
}
$sp = new StrictProps();
try { echo $sp->uninit; } catch (Error $e) { echo "uninit_direct:", get_class($e), "\n"; }
try { echo $sp->readUninit(); } catch (Error $e) { echo "uninit_method:", get_class($e), "\n"; }
$sp->setRo(12);
echo "ro_ok:", $sp->ro, "\n";
try { $sp->ro = 13; } catch (Error $e) { echo "ro_err:", get_class($e), "\n"; }

// 8. Late static binding (static::class, static::$prop, static::method)
class ParentLsb {
    protected static string $tag = 'P';
    public function who(): string { return static::class . ':' . static::$tag . ':' . static::label(); }
    public static function label(): string { return 'parent'; }
}
class ChildLsb extends ParentLsb {
    protected static string $tag = 'C';
    public static function label(): string { return 'child'; }
}
$p = new ParentLsb();
$ch = new ChildLsb();
foreach ([$p, $ch, $p, $ch] as $o) {
    echo "lsb:", $o->who(), "\n";
}

// 9. Exceptions and backtraces (short method must preserve exact frame in trace!)
class Tracer {
    public int $x = 1;
    public function div(int $a, int $b): int { return intdiv($a, $b); }
    public function boom(int $a): int { return $a > 0 ? $a : throw new RuntimeException("bad:$a"); }
}
$tr = new Tracer();
echo "trace_ok:", $tr->div(10, 2), ":", $tr->boom(5), "\n";
try {
    $tr->div(10, 0);
} catch (DivisionByZeroError $e) {
    $f = $e->getTrace()[0];
    echo "div_trace:", ($f['class'] ?? ''), "::", $f['function'], "\n";
}
try {
    $tr->boom(0);
} catch (RuntimeException $e) {
    $f = $e->getTrace()[0];
    echo "boom_trace:", ($f['class'] ?? ''), "::", $f['function'], ":", $e->getMessage(), "\n";
}

// 10. func_get_args / func_num_args
class VarArgs {
    public function inspect($a, $b = 2) {
        return func_num_args() . ':' . implode(',', func_get_args());
    }
}
$va = new VarArgs();
for ($i = 0; $i < 2; $i++) {
    echo "fga:", $va->inspect(1), "|", $va->inspect(1, 3), "|", $va->inspect(1, 3, 5), "\n";
}

// 11. Destructor order
class Dtor {
    public function __construct(public string $name) {}
    public function __destruct() { echo "dtor:", $this->name, "\n"; }
    public function id(int $x): int { return $x + 1; }
}
function testDtor() {
    $a = new Dtor('A');
    $v = (new Dtor('tmp'))->id(5);
    echo "after_tmp:$v\n";
    $b = new Dtor('B');
    return $a->id(10);
}
echo "dtor_res:", testDtor(), "\n";

// 12. Generators
class GenHost {
    public function seq(int $n): Generator {
        for ($i = 0; $i < $n; $i++) {
            $k = yield $i * 2;
            if ($k !== null) { echo "sent:$k\n"; }
        }
    }
}
$gh = new GenHost();
$g = $gh->seq(3);
echo "gen:", $g->current(), ",";
$g->send(77);
echo $g->current(), ",";
$g->next();
echo $g->current(), "\n";

// 13. Callbacks that re-enter PHP (including error handler & array_map)
class Reenter {
    public int $n = 2;
    public function mul(int $x): int { return $x * $this->n; }
}
$re = new Reenter();
$mapped = array_map([$re, 'mul'], [1, 2, 3, 4]);
echo "reenter_map:", implode(',', $mapped), "\n";
$eh_hits = 0;
set_error_handler(function ($errno, $errstr) use ($re, &$eh_hits) {
    $eh_hits += $re->mul(3);
    return true;
});
$undef_res = $re->mul($not_defined_var ?? 1) + @$not_defined_var;
restore_error_handler();
echo "reenter_eh:", $undef_res, ":", $eh_hits, "\n";
--EXPECT--
ref_prop:42:42
ref_arg:8:9:9
ref_ret:99
defaults:321:305:14
named:31:28
weak:9.5:4
weak:9.5:4
weak:9.5:4
typeerr:TypeError
hook:10:10
hook:50:50
hook_end:60
magic:7|9 / 71|ping:2 / 7|10 / 71|ping:3
lazy_pre:10:15
lazy_ghost:init_ghost
55:60
lazy_proxy:init_proxy
93:88
uninit_direct:Error
uninit_method:Error
ro_ok:12
ro_err:Error
lsb:ParentLsb:P:parent
lsb:ChildLsb:C:child
lsb:ParentLsb:P:parent
lsb:ChildLsb:C:child
trace_ok:5:5
div_trace:::intdiv
boom_trace:Tracer::boom:bad:0
fga:1:1|2:1,3|3:1,3,5
fga:1:1|2:1,3|3:1,3,5
dtor_res:dtor:tmp
after_tmp:6
dtor:A
dtor:B
11
gen:0,sent:77
2,4
reenter_map:2,4,6,8
reenter_eh:2:6
