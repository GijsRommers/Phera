<?php
declare(strict_types=1);

namespace Training\Planning;

use ArrayAccess;
use Closure;

/** Reads and writes deep in arrays and objects: `jobs.*.person`. */
final class Reach
{
    public static function into(mixed $from, string|int|array|null $path, mixed $default = null): mixed
    {
        if ($path === null) {
            return $from;
        }
        $path = is_array($path) ? $path : explode('.', (string) $path);
        while (($step = array_shift($path)) !== null) {
            if ($step === '*') {
                $all = [];
                foreach (is_iterable($from) ? $from : [] as $item) {
                    $all[] = self::into($item, $path);
                }
                return in_array('*', $path, true) ? array_merge(...array_filter($all, is_array(...))) : $all;
            }
            if (is_numeric($step)) {
                $step = (int) $step;
            }
            if (self::open($from) && self::has($from, $step)) {
                $from = $from[$step];
            } elseif (is_object($from) && isset($from->{$step})) {
                $from = $from->{$step};
            } else {
                return self::value($default);
            }
        }
        return $from;
    }

    public static function write(array &$into, string $path, mixed $value): void
    {
        $steps = explode('.', $path);
        $last = array_pop($steps);
        $place = &$into;
        foreach ($steps as $step) {
            if (!isset($place[$step]) || !is_array($place[$step])) {
                $place[$step] = [];
            }
            $place = &$place[$step];
        }
        $place[$last] = $value;
    }

    /** Lays the second over the first, at every depth. */
    public static function lay(array $under, array $over): array
    {
        foreach ($over as $key => &$value) {
            if (is_int($key)) {
                $under[] = $value;
            } elseif (is_array($value) && is_array($under[$key] ?? null)) {
                $under[$key] = self::lay($under[$key], $value);
            } else {
                $under[$key] = $value;
            }
        }
        return $under;
    }

    public static function flat(array $values, string $before = ''): array
    {
        $flat = [];
        foreach ($values as $key => $value) {
            if (is_array($value) && $value !== []) {
                $flat += self::flat($value, "$before$key.");
            } else {
                $flat[$before . $key] = $value;
            }
        }
        return $flat;
    }

    public static function open(mixed $value): bool
    {
        return is_array($value) || $value instanceof ArrayAccess;
    }

    public static function has(array|ArrayAccess $values, string|int $key): bool
    {
        return $values instanceof ArrayAccess ? $values->offsetExists($key) : array_key_exists($key, $values);
    }

    public static function value(mixed $value, mixed ...$arguments): mixed
    {
        return $value instanceof Closure ? $value(...$arguments) : $value;
    }
}
