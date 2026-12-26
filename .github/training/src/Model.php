<?php
declare(strict_types=1);

namespace Training;

use ArrayAccess;
use DateTimeImmutable;
use JsonSerializable;

abstract class Model implements ArrayAccess, JsonSerializable
{
    /** @var array<string, string> */
    protected array $casts = [];
    /** @var array<string, mixed> */
    protected array $relations = [];

    final public function __construct(protected array $attributes = []) {}

    public static function hydrate(iterable $rows): Collection
    {
        $models = [];
        foreach ($rows as $row) {
            $models[] = new static($row);
        }
        return new Collection($models);
    }

    public function __get(string $name): mixed
    {
        return $this->getAttribute($name);
    }

    public function __isset(string $name): bool
    {
        return isset($this->attributes[$name]) || isset($this->relations[$name]);
    }

    public function __set(string $name, mixed $value): void
    {
        $this->attributes[$name] = $value;
    }

    public function setRelation(string $name, mixed $value): static
    {
        $this->relations[$name] = $value;
        return $this;
    }

    public function getAttribute(string $name): mixed
    {
        if (array_key_exists($name, $this->relations)) {
            return $this->relations[$name];
        }
        $value = $this->attributes[$name] ?? null;
        $accessor = 'get' . str_replace('_', '', ucwords($name, '_')) . 'Attribute';
        if (method_exists($this, $accessor)) {
            return $this->$accessor($value);
        }
        return $value === null ? null : match ($this->casts[$name] ?? null) {
            'int' => (int) $value,
            'float' => (float) $value,
            'array' => json_decode($value, true),
            'date' => new DateTimeImmutable($value),
            default => $value,
        };
    }

    public function offsetExists(mixed $offset): bool
    {
        return $this->__isset($offset);
    }

    public function offsetGet(mixed $offset): mixed
    {
        return $this->getAttribute($offset);
    }

    public function offsetSet(mixed $offset, mixed $value): void
    {
        $this->attributes[$offset] = $value;
    }

    public function offsetUnset(mixed $offset): void
    {
        unset($this->attributes[$offset]);
    }

    public function jsonSerialize(): array
    {
        $data = [];
        foreach (array_keys($this->attributes) as $name) {
            $value = $this->getAttribute($name);
            $data[$name] = $value instanceof DateTimeImmutable ? $value->format(DATE_ATOM) : $value;
        }
        return [...$data, ...$this->relations];
    }
}
