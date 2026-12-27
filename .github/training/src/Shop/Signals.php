<?php
declare(strict_types=1);

namespace Training\Shop;

use Closure;
use Training\Container;
use Training\Support\Words;

/** Who wants to know what, by names in which `*` stands for a part. */
final class Signals
{
    /** @var array<string, array<int, list<mixed>>> */
    private array $rules = [];
    /** @var array<string, list<callable>> */
    private array $ready = [];

    public function __construct(private readonly Container $container) {}

    public function on(string $rule, array|string|Closure $listener, int $weight = 0): void
    {
        $this->rules[$rule][$weight][] = $listener;
        $this->ready = [];
    }

    /** @return list<callable> */
    private function listeners(string $event): array
    {
        if (isset($this->ready[$event])) {
            return $this->ready[$event];
        }
        $found = [];
        foreach ($this->rules as $rule => $weights) {
            if (Words::covers($rule, $event)) {
                foreach ($weights as $weight => $listeners) {
                    $found[$weight] = [...$found[$weight] ?? [], ...$listeners];
                }
            }
        }
        krsort($found);
        $ready = [];
        foreach (array_merge(...$found) as $listener) {
            $ready[] = match (true) {
                $listener instanceof Closure => $listener,
                is_string($listener) => $this->container->get($listener),
                default => [$this->container->get($listener[0]), $listener[1] ?? '__invoke'],
            };
        }
        return $this->ready[$event] = $ready;
    }

    public function send(string $event, mixed ...$with): int
    {
        $asked = 0;
        foreach ($this->listeners($event) as $listener) {
            $asked++;
            if (call_user_func($listener, $event, ...$with) === false) {
                break;
            }
        }
        return $asked;
    }
}
