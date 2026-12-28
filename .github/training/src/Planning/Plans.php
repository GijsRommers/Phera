<?php
declare(strict_types=1);

namespace Training\Planning;

/**
 * The shared planner by static calls.
 *
 * @method static array busy()
 * @method static int clashes()
 */
final class Plans
{
    private static array $before = [];

    public static function planner(): Planner
    {
        return Planner::shared();
    }

    public static function before(string $name, callable $action): void
    {
        self::$before[$name][] = $action;
    }

    public static function __callStatic(string $name, array $arguments): mixed
    {
        foreach (self::$before[$name] ?? [] as $action) {
            call_user_func_array($action, [$name, ...$arguments]);
        }
        $planner = static::planner();
        return match (count($arguments)) {
            0 => $planner->$name(),
            1 => $planner->$name($arguments[0]),
            default => $planner->$name(...$arguments),
        };
    }

    public static function reset(): void
    {
        self::$before = [];
    }
}
