<?php
// Native AOT parity fixture across two files: functions and methods of
// parity_cross_lib.php called from this file's compiled bodies by their
// generated names (`super::u1::...`), checked at run time. The generated
// Rust of both files is committed in parity_cross/ and checked by
// tests/generated_parity.rs.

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
