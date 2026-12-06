<?php
// Library half of the cross-file fixture (see parity_cross.php).

function lib_double(int $x): int { return $x * 2; }

function lib_fail(int $x): int {
    if ($x < 0) {
        throw new InvalidArgumentException("negative $x");
    }
    return $x;
}

function lib_trace(): string {
    $t = debug_backtrace();
    return $t[0]['function'] . ':' . $t[0]['line'] . ' < ' . $t[1]['function'];
}

class LibBase {
    public function __construct(protected string $tag = 'base') {}

    public function name(): string { return 'lib'; }

    public function tag(): string { return $this->tag; }

    public static function create(string $tag): static { return new static($tag); }

    public function who(): string { return static::class . '/' . $this->name() . '/' . $this->tag(); }
}
