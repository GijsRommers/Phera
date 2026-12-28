<?php
declare(strict_types=1);

namespace Training\Support;

use Closure;
use LogicException;

/** Methods that are given to a class from outside. */
trait Added
{
    /** @var array<class-string, array<string, Closure>> */
    private static array $added = [];

    public static function add(string $name, Closure $body): void
    {
        self::$added[static::class][$name] = $body;
    }

    private static function added(string $name): Closure
    {
        foreach ([static::class, ...array_values(class_parents(static::class))] as $class) {
            if (isset(self::$added[$class][$name])) {
                return self::$added[$class][$name];
            }
        }
        throw new LogicException("Nobody gave " . static::class . " a method $name");
    }

    public function __call(string $name, array $arguments): mixed
    {
        return self::added($name)->call($this, ...$arguments);
    }

    public static function __callStatic(string $name, array $arguments): mixed
    {
        return Closure::bind(self::added($name), null, static::class)(...$arguments);
    }
}
