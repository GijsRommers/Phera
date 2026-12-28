<?php
declare(strict_types=1);

namespace Training\Orm;

use ArrayAccess;
use BackedEnum;
use DateTimeInterface;
use JsonSerializable;
use ReflectionClass;
use Training\Support\Moment;
use Training\Support\Rows;
use Training\Support\Words;

/** One row of a table, with its fields as properties. */
abstract class Record implements ArrayAccess, JsonSerializable
{
    /** @var list<string> Fields that no answer shows. */
    protected array $private = [];
    /** @var list<string> Worked-out fields that every answer shows. */
    protected array $extra = [];

    private static ?Connection $connection = null;
    /** @var array<class-string, array<string, Kind>> */
    private static array $kinds = [];
    /** @var array<class-string, array<string, list<callable>>> */
    private static array $listeners = [];

    /** @var array<string, mixed> As the database has them. */
    private array $fields = [];
    /** @var array<string, mixed> */
    private array $before = [];
    /** @var array<string, mixed> */
    private array $values = [];
    /** @var array<string, mixed> */
    private array $related = [];
    private bool $stored = false;

    final public function __construct(array $fields = [])
    {
        self::start();
        foreach ($fields as $name => $value) {
            $this->__set($name, $value);
        }
    }

    public static function use(Connection $connection): void
    {
        self::$connection = $connection;
    }

    /** Once for each class: its kinds, and what its traits want to start. */
    private static function start(): void
    {
        if (isset(self::$kinds[static::class])) {
            return;
        }
        $class = new ReflectionClass(static::class);
        $kinds = [];
        foreach ($class->getAttributes(Kind::class) as $attribute) {
            $kind = $attribute->newInstance();
            $kinds[$kind->field] = $kind;
        }
        self::$kinds[static::class] = $kinds;
        foreach (class_uses(static::class) as $trait) {
            $start = 'start' . basename(str_replace('\\', '/', $trait));
            if ($class->hasMethod($start)) {
                static::$start();
            }
        }
    }

    public static function table(): string
    {
        $name = strrchr(static::class, '\\');
        return Words::many(Words::under(substr($name, 1)), 2);
    }

    public static function stored(array $row): static
    {
        $record = new static();
        $record->fields = $record->before = $row;
        $record->stored = true;
        return $record;
    }

    public static function select(): Select
    {
        return new Select(self::$connection, static::class);
    }

    public static function when(string $moment, callable $listener): void
    {
        self::$listeners[static::class][$moment][] = $listener;
    }

    private function tell(string $moment): bool
    {
        foreach (self::$listeners[static::class][$moment] ?? [] as $listener) {
            if ($listener($this) === false) {
                return false;
            }
        }
        return true;
    }

    public function raw(string $name): mixed
    {
        return $this->fields[$name] ?? null;
    }

    public function relate(string $name, mixed $related): void
    {
        $this->related[$name] = $related;
    }

    public function __get(string $name): mixed
    {
        if (array_key_exists($name, $this->values)) {
            return $this->values[$name];
        }
        $worked = 'show' . Words::pascal($name);
        if (method_exists($this, $worked)) {
            return $this->$worked($this->fields[$name] ?? null);
        }
        if (array_key_exists($name, $this->fields)) {
            return $this->values[$name] = $this->incoming($name, $this->fields[$name]);
        }
        if (array_key_exists($name, $this->related)) {
            return $this->related[$name];
        }
        if (method_exists($this, $name)) {
            return $this->related[$name] = $this->$name()->read();
        }
        return null;
    }

    public function __set(string $name, mixed $value): void
    {
        $this->fields[$name] = $this->outgoing($name, $value);
        unset($this->values[$name]);
    }

    public function __isset(string $name): bool
    {
        return isset($this->fields[$name]) || isset($this->related[$name]);
    }

    public function __unset(string $name): void
    {
        unset($this->fields[$name], $this->values[$name], $this->related[$name]);
    }

    public static function __callStatic(string $name, array $arguments): mixed
    {
        return static::select()->$name(...$arguments);
    }

    private function incoming(string $name, mixed $value): mixed
    {
        $kind = self::$kinds[static::class][$name] ?? null;
        if ($kind === null || $value === null) {
            return $value;
        }
        return match ($kind->type) {
            'int' => (int) $value,
            'bool' => (bool) $value,
            'money' => (int) $value / 100,
            'json' => json_decode($value, true, flags: JSON_THROW_ON_ERROR),
            'list' => $value === '' ? [] : explode(',', $value),
            'moment' => Moment::at($value),
            'enum' => $kind->enum::from($value),
        };
    }

    private function outgoing(string $name, mixed $value): mixed
    {
        $kind = self::$kinds[static::class][$name] ?? null;
        return match (true) {
            $value === null, $kind === null => $value,
            $value instanceof DateTimeInterface => $value->format('Y-m-d H:i:s'),
            $value instanceof BackedEnum => $value->value,
            $kind->type === 'json' => json_encode($value, JSON_UNESCAPED_UNICODE),
            $kind->type === 'list' => is_array($value) ? implode(',', $value) : $value,
            $kind->type === 'money' => (int) round($value * 100),
            $kind->type === 'bool' => $value ? 1 : 0,
            $kind->type === 'int' => (int) $value,
            default => $value,
        };
    }

    /** @return array<string, mixed> */
    public function changes(): array
    {
        return array_filter($this->fields, fn(mixed $value, string $name): bool => !array_key_exists($name, $this->before) || $this->before[$name] !== $value, ARRAY_FILTER_USE_BOTH);
    }

    public function save(): bool
    {
        if (!$this->tell('saving')) {
            return false;
        }
        $changes = $this->changes();
        if ($changes !== []) {
            $names = array_keys($changes);
            if ($this->stored) {
                $sets = implode(', ', array_map(static fn(string $name): string => "\"$name\" = ?", $names));
                self::$connection->run(sprintf('update "%s" set %s where id = ?', static::table(), $sets), [...array_values($changes), $this->fields['id']]);
            } else {
                $marks = rtrim(str_repeat('?, ', count($names)), ', ');
                self::$connection->run(sprintf('insert into "%s" ("%s") values (%s)', static::table(), implode('", "', $names), $marks), array_values($changes));
                $this->fields['id'] ??= self::$connection->lastId();
                $this->stored = true;
            }
            $this->before = $this->fields;
        }
        return $this->tell('saved');
    }

    public function delete(): void
    {
        self::$connection->run(sprintf('delete from "%s" where id = ?', static::table()), [$this->fields['id']]);
        $this->stored = false;
        $this->tell('deleted');
    }

    protected function many(string $target, ?string $field = null): Relation
    {
        return Relation::many($this, $target, $field ?? Words::under(basename(str_replace('\\', '/', static::class))) . '_id');
    }

    protected function one(string $target, ?string $field = null): Relation
    {
        return Relation::one($this, $target, $field ?? Words::under(basename(str_replace('\\', '/', $target))) . '_id');
    }

    public function toArray(): array
    {
        $shown = [];
        foreach (array_diff(array_keys($this->fields), $this->private) as $name) {
            $value = $this->__get($name);
            $shown[$name] = match (true) {
                $value instanceof Moment => $value->jsonSerialize(),
                $value instanceof BackedEnum => $value->value,
                default => $value,
            };
        }
        foreach ($this->extra as $name) {
            $shown[$name] = $this->__get($name);
        }
        foreach ($this->related as $name => $related) {
            $shown[Words::camel($name)] = match (true) {
                $related instanceof self => $related->toArray(),
                $related instanceof Rows => array_map(static fn(self $record): array => $record->toArray(), $related->toArray()),
                default => $related,
            };
        }
        return $shown;
    }

    public function jsonSerialize(): array
    {
        return $this->toArray();
    }

    public function offsetExists(mixed $offset): bool
    {
        return $this->__get($offset) !== null;
    }

    public function offsetGet(mixed $offset): mixed
    {
        return $this->__get($offset);
    }

    public function offsetSet(mixed $offset, mixed $value): void
    {
        $this->__set($offset, $value);
    }

    public function offsetUnset(mixed $offset): void
    {
        $this->__unset($offset);
    }
}
