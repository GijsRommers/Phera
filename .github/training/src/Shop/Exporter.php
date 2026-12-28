<?php
declare(strict_types=1);

namespace Training\Shop;

use BackedEnum;
use DateTimeInterface;
use DateTimeImmutable;
use ReflectionClass;
use ReflectionEnum;
use ReflectionMethod;
use ReflectionNamedType;
use ReflectionProperty;
use ReflectionUnionType;
use SplObjectStorage;
use Training\Support\Words;

/** Objects to arrays and back, by what their classes say. */
final class Exporter
{
    /** @var array<class-string, list<array{string, ReflectionProperty|ReflectionMethod, Shown}>> */
    private array $plans = [];
    private SplObjectStorage $busy;

    public function __construct()
    {
        $this->busy = new SplObjectStorage();
    }

    private function plan(string $class): array
    {
        if (isset($this->plans[$class])) {
            return $this->plans[$class];
        }
        $reflection = new ReflectionClass($class);
        $plan = [];
        foreach ([...$reflection->getProperties(ReflectionProperty::IS_PUBLIC), ...$reflection->getMethods(ReflectionMethod::IS_PUBLIC)] as $member) {
            $attributes = $member->getAttributes(Shown::class);
            if ($attributes === []) {
                continue;
            }
            $shown = $attributes[0]->newInstance();
            $plan[] = [$shown->as ?? Words::under($member->getName()), $member, $shown];
        }
        usort($plan, static fn(array $a, array $b): int => [$a[2]->order, $a[0]] <=> [$b[2]->order, $b[0]]);
        return $this->plans[$class] = $plan;
    }

    public function export(mixed $value, string $group = 'all'): mixed
    {
        if ($value === null || is_scalar($value)) {
            return $value;
        }
        if (is_iterable($value)) {
            $list = [];
            foreach ($value as $key => $item) {
                $list[$key] = $this->export($item, $group);
            }
            return $list;
        }
        if ($value instanceof DateTimeInterface) {
            return $value->format(DateTimeInterface::RFC3339);
        }
        if ($value instanceof BackedEnum) {
            return $value->value;
        }
        if ($this->busy->offsetExists($value)) {
            return ['again' => $value::class];
        }
        $this->busy->offsetSet($value, true);
        try {
            $result = [];
            foreach ($this->plan($value::class) as [$name, $member, $shown]) {
                if (!in_array($group, $shown->groups, true)) {
                    continue;
                }
                $result[$name] = $this->export($member instanceof ReflectionMethod ? $member->invoke($value) : $member->getValue($value), $group);
            }
            return $result;
        } finally {
            $this->busy->offsetUnset($value);
        }
    }

    /**
     * @template T of object
     * @param class-string<T> $class
     * @return T
     */
    public function import(string $class, array $data): object
    {
        $arguments = [];
        foreach (new ReflectionMethod($class, '__construct')->getParameters() as $parameter) {
            $name = $parameter->getName();
            $key = Words::under($name);
            if (!array_key_exists($key, $data)) {
                if (!$parameter->isDefaultValueAvailable()) {
                    throw new \InvalidArgumentException("$class needs $key");
                }
                continue;
            }
            $type = $parameter->getType();
            $types = $type instanceof ReflectionUnionType ? $type->getTypes() : [$type];
            $arguments[$name] = $this->fitted($data[$key], array_values(array_filter($types, static fn(mixed $type): bool => $type instanceof ReflectionNamedType)));
        }
        return new $class(...$arguments);
    }

    /** @param list<ReflectionNamedType> $types */
    private function fitted(mixed $value, array $types): mixed
    {
        foreach ($types as $type) {
            $name = $type->getName();
            if ($value === null && $type->allowsNull()) {
                return null;
            }
            if ($type->isBuiltin()) {
                if (get_debug_type($value) === $name || $name === 'mixed') {
                    return $value;
                }
                if ($name === 'float' && is_numeric($value)) {
                    return (float) $value;
                }
                continue;
            }
            return match (true) {
                is_a($name, BackedEnum::class, true) => new ReflectionEnum($name)->getBackingType()->getName() === 'int' ? $name::from((int) $value) : $name::from((string) $value),
                is_a($name, DateTimeInterface::class, true) => new DateTimeImmutable($value),
                is_array($value) => $this->import($name, $value),
                default => $value,
            };
        }
        return $value;
    }
}
