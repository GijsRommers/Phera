<?php
// Runs a script while an object with a destructor lives, as the logger of an
// application does for the whole request. Phera then runs loops of their own,
// which look for a due destructor wherever a value is released.

final class Buffer
{
    public function __construct(private array $lines = []) {}

    public function add(string $line): void
    {
        $this->lines[] = $line;
    }

    public function __destruct()
    {
        $this->lines = [];
    }
}

$buffer = new Buffer();
$buffer->add($argv[1]);
require $argv[1];
