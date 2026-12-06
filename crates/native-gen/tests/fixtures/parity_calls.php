<?php
// Native AOT parity fixture: compiled bodies calling compiled bodies.
// The generated Rust for this file is committed as parity_calls.rs and
// checked by tests/generated_parity.rs.

function leaf(int $x): int { return $x * 2 + 1; }

function middle(int $n): int {
    $sum = 0;
    for ($i = 0; $i < $n; $i++) {
        $sum += leaf($i);
    }
    return $sum;
}

final class Node {
    public function __construct(public string $tag) {}

    // Deeper than the native depth bound: the compiled body hands the
    // deeper calls back to the VM's loop.
    public function depth(int $n): string {
        if ($n === 0) {
            return $this->tag;
        }
        return $this->depth($n - 1) . '';
    }

    public static function make(string $tag): static {
        return new static($tag);
    }
}

function count_down(int $n): int {
    return $n === 0 ? 0 : 1 + count_down($n - 1);
}

function thrower(int $n): int {
    if ($n > 2) {
        throw new RuntimeException("too big: $n");
    }
    return $n;
}

function catcher(int $n): string {
    try {
        return 'ok ' . thrower($n);
    } catch (RuntimeException $e) {
        return 'caught ' . $e->getMessage() . ' at line ' . $e->getLine();
    } finally {
        echo "finally $n\n";
    }
}

function trace_inner(): array {
    $out = [];
    foreach (debug_backtrace() as $frame) {
        $out[] = ($frame['function'] ?? '?') . ':' . ($frame['line'] ?? '-');
    }
    return $out;
}

function trace_outer(): string {
    return implode(' < ', trace_inner());
}

function uses_args(): string {
    return func_num_args() . ':' . implode(',', func_get_args());
}

function uses_scope(array $values): string {
    extract($values);
    $name = 'b';
    $$name = 'dynamic';
    return implode(',', compact('a', 'b'));
}

function closures(int $base): int {
    $total = 0;
    $add = function (int $x) use (&$total, $base): void { $total += $x + $base; };
    foreach ([1, 2, 3] as $x) {
        $add($x);
    }
    return $total;
}

echo middle(100), "\n";
echo Node::make('deep')->depth(200), "\n";
echo count_down(150), "\n";
echo catcher(1), "\n";
echo catcher(5), "\n";
echo trace_outer(), "\n";
echo uses_args(1, 2, 3), "\n";
echo uses_scope(['a' => 'x', 'b' => 'y']), "\n";
echo closures(10), "\n";
try {
    thrower(9);
} catch (RuntimeException $e) {
    echo get_class($e), ' line ', $e->getLine(), ' ', count($e->getTrace()), "\n";
}
echo loop_finally(10), "\n";

function loop_finally(int $n): int {
    $total = 0;
    for ($i = 0; $i < $n; $i++) {
        try {
            if ($i === 3) {
                continue;
            }
            if ($i === 7) {
                break;
            }
            $total += $i;
        } finally {
            $total += 100;
        }
    }
    return $total;
}
