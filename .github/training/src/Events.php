<?php
declare(strict_types=1);

namespace Training;

use Closure;

final class Events
{
    /** @var array<string, list<Closure>> */
    private array $listeners = [];

    public function listen(string $event, Closure $listener): void
    {
        $this->listeners[$event][] = $listener;
    }

    public function dispatch(string $event, mixed ...$payload): int
    {
        $count = 0;
        foreach ($this->listeners[$event] ?? [] as $listener) {
            if ($listener(...$payload) === false) {
                break;
            }
            $count++;
        }
        return $count;
    }
}
