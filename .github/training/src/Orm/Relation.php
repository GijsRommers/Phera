<?php
declare(strict_types=1);

namespace Training\Orm;

use Closure;
use Training\Support\Rows;

/** Records of another table that belong to those of this one, or the other way round. */
final class Relation
{
    /** @param class-string<Record> $target */
    private function __construct(
        private readonly Record $owner,
        private readonly string $target,
        private readonly string $here,
        private readonly string $there,
        private readonly bool $many,
    ) {}

    public static function many(Record $owner, string $target, string $field): self
    {
        return new self($owner, $target, 'id', $field, true);
    }

    public static function one(Record $owner, string $target, string $field): self
    {
        return new self($owner, $target, $field, 'id', false);
    }

    public function read(): Rows|Record|null
    {
        $select = $this->target::select()->where($this->there, '=', $this->owner->raw($this->here));
        return $this->many ? $select->all() : $select->first();
    }

    /** @param list<Record> $owners */
    public function attach(string $name, array $owners, ?Closure $narrow, ?string $deeper): void
    {
        $keys = [];
        foreach ($owners as $owner) {
            $key = $owner->raw($this->here);
            if ($key !== null) {
                $keys[$key] = true;
            }
        }
        $select = $this->target::select()->where($this->there, 'in', array_keys($keys));
        if ($narrow !== null) {
            $narrow($select);
        }
        if ($deeper !== null) {
            $select->with($deeper);
        }
        $found = [];
        foreach ($select->all() as $record) {
            $found[$record->raw($this->there)][] = $record;
        }
        foreach ($owners as $owner) {
            $records = $found[$owner->raw($this->here)] ?? [];
            $owner->relate($name, $this->many ? new Rows($records) : $records[0] ?? null);
        }
    }

    public function __call(string $name, array $arguments): mixed
    {
        return $this->target::select()->where($this->there, '=', $this->owner->raw($this->here))->$name(...$arguments);
    }
}
