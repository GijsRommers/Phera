<?php
declare(strict_types=1);

namespace Training;

use Closure;
use ReflectionClass;
use ReflectionFunctionAbstract;
use ReflectionMethod;
use ReflectionNamedType;

final class Container
{
    /** @var array<string, array{Closure|string, bool}> */
    private array $bindings = [];
    /** @var array<string, object> */
    private array $instances = [];

    public function bind(string $id, Closure|string $concrete, bool $shared = false): void
    {
        $this->bindings[$id] = [$concrete, $shared];
    }

    public function singleton(string $id, Closure|string $concrete): void
    {
        $this->bind($id, $concrete, true);
    }

    public function get(string $id): object
    {
        if (isset($this->instances[$id])) {
            return $this->instances[$id];
        }
        [$concrete, $shared] = $this->bindings[$id] ?? [$id, false];
        $object = $concrete instanceof Closure ? $concrete($this) : $this->build($concrete);
        if ($shared) {
            $this->instances[$id] = $object;
        }
        return $object;
    }

    public function call(array $callable, array $given): mixed
    {
        $method = new ReflectionMethod($callable[0], $callable[1]);
        return $callable[0]->{$callable[1]}(...$this->arguments($method, $given));
    }

    private function build(string $class): object
    {
        $reflection = new ReflectionClass($class);
        $constructor = $reflection->getConstructor();
        return $constructor === null ? new $class() : $reflection->newInstanceArgs($this->arguments($constructor, []));
    }

    private function arguments(ReflectionFunctionAbstract $function, array $given): array
    {
        $arguments = [];
        foreach ($function->getParameters() as $parameter) {
            $name = $parameter->getName();
            $type = $parameter->getType();
            if (array_key_exists($name, $given)) {
                $value = $given[$name];
                $arguments[] = $type instanceof ReflectionNamedType && $type->getName() === 'int' ? (int) $value : $value;
            } elseif ($type instanceof ReflectionNamedType && !$type->isBuiltin()) {
                $arguments[] = $this->get($type->getName());
            } elseif ($parameter->isDefaultValueAvailable()) {
                $arguments[] = $parameter->getDefaultValue();
            }
        }
        return $arguments;
    }
}
