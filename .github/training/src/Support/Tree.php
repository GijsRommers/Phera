<?php
declare(strict_types=1);

namespace Training\Support;

use ArrayAccess;

/** Nested settings: files that return arrays, read and written by path. */
final class Tree implements ArrayAccess
{
    /** @var array<string, mixed> What a path was found to be. */
    private array $known = [];

    public function __construct(private array $root = []) {}

    /** One branch for each PHP file of the directory. */
    public static function fromDirectory(string $directory): self
    {
        $root = [];
        foreach (glob($directory . '/*.php') ?: [] as $file) {
            $root[basename($file, '.php')] = require $file;
        }
        return new self($root);
    }

    public function read(string $path, mixed $otherwise = null): mixed
    {
        if (array_key_exists($path, $this->known)) {
            return $this->known[$path];
        }
        $node = $this->root;
        for ($step = strtok($path, '/'); $step !== false; $step = strtok('/')) {
            if (!is_array($node) || !isset($node[$step])) {
                return $otherwise;
            }
            $node = $node[$step];
        }
        return $this->known[$path] = $node;
    }

    public function write(string $path, mixed $value): static
    {
        $node = &$this->root;
        foreach (explode('/', $path) as $step) {
            if (!is_array($node)) {
                $node = [];
            }
            $node = &$node[$step];
        }
        $node = $value;
        unset($node);
        $this->known = [];
        return $this;
    }

    public function overlay(array $other): static
    {
        $this->root = array_replace_recursive($this->root, $other);
        $this->known = [];
        return $this;
    }

    /** @return iterable<string, scalar|null> Every leaf with its path. */
    public function leaves(?array $node = null, string $prefix = ''): iterable
    {
        foreach ($node ?? $this->root as $name => $value) {
            if (is_array($value)) {
                yield from $this->leaves($value, "$prefix$name/");
            } else {
                yield $prefix . $name => $value;
            }
        }
    }

    public function offsetExists(mixed $offset): bool
    {
        return $this->read($offset) !== null;
    }

    public function offsetGet(mixed $offset): mixed
    {
        return $this->read($offset);
    }

    public function offsetSet(mixed $offset, mixed $value): void
    {
        $this->write($offset, $value);
    }

    public function offsetUnset(mixed $offset): void
    {
        $this->write($offset, null);
    }
}
