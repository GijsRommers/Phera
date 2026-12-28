<?php
// Calls across files to functions and methods in parity_cross_lib.php.

require __DIR__ . '/parity_cross_lib.php';

class Local extends LibBase {
    public function name(): string { return 'local'; }

    public function both(): string { return parent::name() . '+' . $this->name(); }
}

function use_lib(int $x): string { return lib_double($x) . ' ' . lib_trace(); }

function guarded(int $x): string {
    try {
        return 'ok ' . lib_fail($x);
    } catch (InvalidArgumentException $e) {
        return 'caught ' . $e->getMessage() . ' at line ' . $e->getLine();
    }
}

function objects(): string {
    $base = LibBase::create('b');
    $local = Local::create('l');
    return $base->who() . ' ' . $local->who() . ' ' . $local->both() . ' ' . (new Local())->tag();
}

echo use_lib(21), "\n";
echo guarded(3), ' / ', guarded(-1), "\n";
echo objects(), "\n";
