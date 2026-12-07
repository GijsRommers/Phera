<?php
// A12: framed bodies. Functions without a direct form run on Rust locals on
// their own frame, hand the frame to the interpreter at an exact position
// (a call without a direct form, `new`, `clone`, a closure, `throw`...) and
// resume after the call. Every line here must print what PHP 8.5 prints.

class Point
{
    public int $x = 0;
    public int $y = 0;
    public ?Point $next = null;
    public array $tags = [];

    public function __construct(int $x = 0, int $y = 0)
    {
        $this->x = $x;
        $this->y = $y;
    }

    public function getX(): int
    {
        return $this->x;
    }

    public function getY(): int
    {
        return $this->y;
    }

    public function sum(): int
    {
        return $this->x + $this->y;
    }

    public function setX(int $x): static
    {
        $this->x = $x;
        return $this;
    }

    public function note(string $what): void
    {
        echo "note $what\n";
    }

    public function __clone()
    {
        echo "clone {$this->x}\n";
    }
}

function trace_line(): string
{
    $parts = [];
    foreach (debug_backtrace() as $frame) {
        $parts[] = ($frame['class'] ?? '') . ($frame['type'] ?? '') . $frame['function'] . ':' . ($frame['line'] ?? '-');
    }
    return implode(' < ', $parts);
}

function count_args()
{
    return count(func_get_args()) . ':' . implode(',', func_get_args());
}

function arg_values($a, $b)
{
    $a = $a * 10;
    return implode(',', func_get_args());
}

// No direct form (it reads its arguments): a call of it is an island.
function plain_value($v = null)
{
    return func_num_args() > 0 ? $v : null;
}

class Noisy
{
    public function __construct(public string $name)
    {
        echo "make {$this->name}\n";
    }

    public function __destruct()
    {
        echo "drop {$this->name}\n";
    }
}

class Walker
{
    public int $steps = 0;
    public array $seen = [];
    public ?Point $last = null;

    // A committed write, a call of a function without a direct form, then
    // direct calls again after the body resumes.
    public function step(Point $p): int
    {
        $this->steps = $this->steps + 1;
        $p->note("step {$this->steps}");
        $a = $p->getX() + $p->getY();
        $b = $p->sum() * 2;
        return $a + $b + $this->steps;
    }

    // A write, then a `throw` (`new` and `throw` are islands): the write
    // stays, made once.
    public function risky(Point $p, int $limit): int
    {
        $this->steps = $this->steps + 10;
        $v = $p->getX() + $p->sum();
        if ($v > $limit) {
            throw new RuntimeException("too big $v");
        }
        return $v + $p->getY();
    }

    // A backtrace taken below a framed body.
    public function deep(Point $p): string
    {
        $x = $p->getX() + $p->getY();
        $line = trace_line();
        return $line . ' x=' . ($x + $p->sum());
    }

    // `clone` and `new` in the middle.
    public function copyAndMove(Point $p): Point
    {
        $s = $p->sum() + $p->getX();
        $q = clone $p;
        $q->x = $q->getX() + $s;
        $r = new Point($q->getX(), $p->getY() + 1);
        $r->next = $q;
        $this->last = $r;
        return $r;
    }

    // A closure made and called.
    public function viaClosure(Point $p): int
    {
        $base = $p->getX() + $p->sum();
        $f = function ($n) use ($base) {
            return $n + $base;
        };
        return $f($p->getY()) + $p->getX();
    }

    // Dynamic properties of a `stdClass`.
    public function dynamic(Point $p, string $name): object
    {
        $o = new stdClass();
        $o->a = $p->getX() + $p->sum();
        $o->{$name} = $p->getY();
        $o->b = $p->sum();
        return $o;
    }

    // `func_get_args()` in a callee, and of a changed parameter.
    public function argsOf(Point $p): string
    {
        $x = $p->getX() + $p->sum();
        return count_args($x, $p->getY(), 7) . ' ' . arg_values($x, $p->getY());
    }

    // An object with a destructor made here: the rest runs guarded.
    public function withDestructor(Point $p): int
    {
        $n = $p->getX() + $p->sum();
        $d = new Noisy("n$n");
        $m = $p->getY() + $n;
        unset($d);
        echo "after unset\n";
        return $m + $p->sum();
    }

    // A loop calling a function without a direct form each round.
    public function loop(Point $p, int $rounds): int
    {
        $total = 0;
        $i = 0;
        while ($i < $rounds) {
            $total = $total + $p->getX() + $i;
            $p->note("round $i");
            $i++;
        }
        return $total + $p->sum();
    }

    // try/catch around a call that throws: the handler runs in this frame.
    public function guarded(Point $p, int $limit): string
    {
        $before = $p->getX() + $p->sum();
        try {
            $v = $this->risky($p, $limit);
            $out = "ok $v";
        } catch (RuntimeException $e) {
            $out = 'caught ' . $e->getMessage() . ' line ' . $e->getLine();
        }
        return $out . ' ' . ($before + $p->getY()) . ' steps ' . $this->steps;
    }

    // A reference made in the body (an island): the frame stays the
    // interpreter's afterwards.
    public function byReference(Point $p): int
    {
        $x = $p->getX() + $p->sum();
        $r = &$x;
        $r = $r + 100;
        $p->note("ref $x");
        return $x + $p->getY();
    }

    // A static variable (a reference to the static).
    public function counter(Point $p): int
    {
        static $calls = 0;
        $calls = $calls + 1;
        $v = $p->getX() + $p->sum();
        $p->note("counter $calls");
        return $v + $calls;
    }

    // Recursion through a function without a direct form.
    public function countdown(Point $p, int $n): int
    {
        $here = $p->getX() + $p->getY();
        if ($n <= 0) {
            return $here;
        }
        $p->tags[] = $n;
        return $this->countdown($p, $n - 1) + $here;
    }

    // A write through a direct form that writes (a setter), then a call
    // without a form, then a read of what was written.
    public function setterThenCall(Point $p, int $x): int
    {
        $old = $p->getX() + $p->sum();
        $p->setX($x);
        $p->note("set {$p->x}");
        return $old + $p->getX() + $p->sum();
    }

    // An exception from a callee, not caught here: the trace shows this
    // frame at the call's line.
    public function rethrows(Point $p): int
    {
        $v = $p->getX() + $p->sum();
        return $v + $this->risky($p, 0);
    }

    public function twice(int $n): int
    {
        return $n * 2;
    }

    // A call of a direct form whose argument holds a call without one and a
    // `?:`: the body must not resume between the two.
    public function ternaryArg(Point $p, $name = null): int
    {
        $v = $p->getX() + $p->sum();
        return $this->twice($name = plain_value($name) ?: $p->getY()) + $v + $name;
    }
}

$p = new Point(3, 4);
$w = new Walker();

echo $w->step($p), "\n";
echo $w->step($p), "\n";
echo $w->risky($p, 100), ' ', $w->steps, "\n";
try {
    $w->risky($p, 5);
} catch (RuntimeException $e) {
    echo 'caught ', $e->getMessage(), ' line ', $e->getLine(), ' steps ', $w->steps, "\n";
}
echo $w->deep($p), "\n";
$r = $w->copyAndMove($p);
echo $r->x, ' ', $r->y, ' ', $r->next->x, ' ', $p->x, "\n";
echo $w->viaClosure($p), "\n";
var_dump($w->dynamic($p, 'z'));
echo $w->argsOf($p), "\n";
echo $w->withDestructor($p), "\n";
echo $w->loop($p, 3), "\n";
echo $w->guarded($p, 100), "\n";
echo $w->guarded($p, 1), "\n";
echo $w->byReference($p), "\n";
echo $w->byReference($p), "\n";
echo $w->counter($p), ' ', $w->counter($p), "\n";
echo $w->countdown($p, 5), ' ', implode(',', $p->tags), "\n";
echo $w->setterThenCall($p, 9), ' ', $p->x, "\n";
try {
    $w->rethrows($p);
} catch (RuntimeException $e) {
    echo $e->getMessage(), "\n", $e->getTraceAsString(), "\n";
}
echo $w->ternaryArg($p), ' ', $w->ternaryArg($p, 5), ' ', $w->ternaryArg($p, '6'), "\n";
// Many rounds: the bodies stay on and keep matching.
$sum = 0;
$q = new Point(1, 2);
for ($i = 0; $i < 300; $i++) {
    ob_start();
    $sum += $w->step($q) + $w->viaClosure($q) + $w->setterThenCall($q, $i % 7)
        + $w->ternaryArg($q, $i % 3) + $w->ternaryArg($q, (string) ($i % 4));
    ob_end_clean();
}
echo $sum, ' ', $w->steps, ' ', $q->x, "\n";
