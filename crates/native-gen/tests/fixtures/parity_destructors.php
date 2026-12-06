<?php
// Native AOT parity fixture: destructor order under the guarded loop.
// The generated Rust for this file is committed as parity_destructors.rs
// and checked by tests/generated_parity.rs.

final class Watch {
    public function __construct(public string $name) { echo "make {$this->name}\n"; }
    public function __destruct() { echo "drop {$this->name}\n"; }
}

function scoped(string $name): int {
    $w = new Watch($name);
    echo "in scoped {$w->name}\n";
    return strlen($name);
}

function replace(): void {
    $a = new Watch('first');
    $a = new Watch('second');
    echo "replaced\n";
    unset($a);
    echo "unset done\n";
}

function nested(int $n): int {
    $w = new Watch("level $n");
    if ($n === 0) {
        return 0;
    }
    return 1 + nested($n - 1);
}

function throws_with_watch(): void {
    $w = new Watch('thrown');
    throw new LogicException('boom');
}

echo scoped('one'), "\n";
replace();
echo nested(3), "\n";
try {
    throws_with_watch();
} catch (LogicException $e) {
    echo "caught {$e->getMessage()} line {$e->getLine()}\n";
}
$keep = new Watch('global');
echo "end\n";
