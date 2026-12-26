<?php
// Object arguments of methods: each call site runs more than once, so the
// second round goes through the record the first one made.
interface Shape { function area(): float; }
interface Named {}
class Base implements Shape { function area(): float { return 1.5; } }
class Child extends Base implements Named { function __toString(): string { return 'child'; } }
class Other {}
class Loud { function __construct(public string $n) {} function __destruct() { echo "gone {$this->n}\n"; } }
class Bag implements IteratorAggregate { function getIterator(): Iterator { return new ArrayIterator([1, 2]); } }

class Taker {
    function named(Base $a) { $x = $a; return get_class($x); }
    function face(Shape $a) { $x = $a; return get_class($x); }
    function late(string $s, int $i, Shape $a) { $x = $a; return $s . $i . get_class($x); }
    function first(Shape $a, string $s, int $i) { $x = $a; return $s . $i . get_class($x); }
    function pair(Base $a, Shape $b, ?Other $c = null) { $x = $a === $b; return var_export($x, true) . get_debug_type($c); }
    function either(Base|Other|int $a) { $x = $a; return get_debug_type($x); }
    function both(Shape&Named $a) { $x = $a; return get_debug_type($x); }
    function mixedForm((Shape&Named)|Other|null $a) { $x = $a; return get_debug_type($x); }
    function own(self $a) { $x = $a; return get_debug_type($x); }
    function call(callable $f, int $n) { $x = $f; return $x($n); }
    function closure(Closure $f, int $n) { $x = $f; return $x($n); }
    function any(object $a, mixed $b) { $x = $a; return get_debug_type($x) . get_debug_type($b); }
    function walk(iterable $a) { $n = 0; foreach ($a as $v) { $n += $v; } return $n; }
    function text(string $a, Base $b) { $x = $a; return $x . get_debug_type($b); }
    function wide(Base $a, float $f) { $x = $f; return var_export($x, true); }
    function wideFirst(float $f, Base $a) { $x = $f; return var_export($x, true); }
    function change(Base $a, array $list) { $list[] = 1; $a = null; return count($list) . get_debug_type($a); }
    function hold(Loud $l, int $i) { $x = $l; $l = null; $x = null; echo "after $i\n"; return $i; }
    function rest(Base $a, ...$more) { $x = $a; return count($more); }
    function ref(Base $a, &$out) { $x = $a; $out = get_class($x); return 1; }
    function trace(Base $a, int $i, $z = 9) { $x = debug_backtrace()[0]; return count($x['args']) . $x['line'] . get_class($x['args'][0]); }
}
class SubTaker extends Taker {}

function attempt(callable $f): void {
    try { $v = $f(); echo var_export($v, true), "\n"; }
    catch (Throwable $e) { echo get_class($e), ': ', preg_replace('/, called in .*? on line/', ', called on line', $e->getMessage()), ' @', $e->getLine(), "\n"; }
}

set_error_handler(function ($no, $text, $file, $line) { echo "[$text @$line]\n"; return true; });
$t = new Taker; $b = new Base; $c = new Child; $o = new Other; $list = [1];
foreach ([1, 2, 3] as $round) {
    echo "round $round\n";
    echo $t->named($b), $t->named($c), $t->face($c), $t->late('s', $round, $b), $t->first($c, 's', $round), "\n";
    echo $t->pair($b, $b), $t->pair($b, $c, $o), $t->pair($c, $c, null), "\n";
    echo $t->either($b), $t->either($o), $t->either($round), $t->both($c), $t->mixedForm($c), $t->mixedForm($o), $t->mixedForm(null), "\n";
    echo $t->own($t), $t->own(new SubTaker), "\n";
    $double = fn($n) => $n * 2;
    echo $t->call($double, $round), $t->call('abs', -$round), $t->closure($double, $round), "\n";
    echo $t->any($b, $c), $t->walk(new Bag), $t->walk([3, 4]), $t->text($c, $c), "\n";
    echo $t->wide($b, $round), $t->wideFirst($round, $b), $t->change($b, $list), count($list), get_class($b), "\n";
    echo $t->rest($b), $t->rest($b, $c, 1), $t->ref($b, $out), $out, $t->trace($b, $round), $t->trace($c, $round, 1), "\n";
    $loud = new Loud("kept $round");
    $t->hold($loud, $round);
    $t->hold(new Loud("passed $round"), $round);
    unset($loud);
    echo "--\n";
}

// One site that meets accepted, coerced and refused values in turn.
foreach ([$b, $o, $c, null, 5, 'x', $b] as $v) {
    attempt(function () use ($t, $v) { return $t->named($v); });
    attempt(function () use ($t, $v) { return $t->late('n', '7', $v); });
    attempt(function () use ($t, $v) { return $t->pair($v, $v); });
    attempt(function () use ($t, $v) { return $t->either($v); });
    attempt(function () use ($t, $v) { return $t->both($v); });
    attempt(function () use ($t, $v) { return $t->mixedForm($v); });
    attempt(function () use ($t, $v) { return $t->own($v); });
    attempt(function () use ($t, $v) { return $t->call($v, 1); });
    attempt(function () use ($t, $v) { return $t->wide($v, '2.5'); });
}
foreach (['4', 4, 4.0, 4.5, true, 'no', $b] as $v) {
    attempt(function () use ($t, $b, $v) { return $t->first($b, 'i', $v); });
    attempt(function () use ($t, $b, $v) { return $t->wide($b, $v); });
}
// A reference and an undefined variable after an object.
$n = 6; $r = &$n; $same = $b; $rb = &$same;
foreach ([1, 2] as $round) {
    echo $t->first($b, 's', $r), $t->named($rb), $t->pair($rb, $b), "\n";
    attempt(fn() => $t->any($b, $missing));
    attempt(fn() => $t->pair($b, $missing));
}
// A refused later argument leaves the accepted object with one owner less.
foreach ([1, 2] as $round) {
    attempt(function () use ($t, $round) { return $t->hold(new Loud("refused $round"), 'word'); });
    echo "next\n";
}
// A type whose class is declared only after the first refusal.
class Early { function take(Later $x) { $y = $x; return get_class($y); } }
$e = new Early;
foreach ([1, 2, 3] as $round) {
    if ($round === 2) { eval('class Later {} class Latest extends Later {}'); }
    $arg = $round === 1 ? $b : ($round === 2 ? new Later : new Latest);
    attempt(function () use ($e, $arg) { return $e->take($arg); });
}
