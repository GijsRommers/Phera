<?php
declare(strict_types=1);

namespace Training\Http;

use Closure;

final class Routes
{
    /** @var array<string, list<Route>> */
    private array $byMethod = [];
    /** @var array<string, Route> */
    private array $byName = [];
    private string $prefix = '';
    private array $steps = [];

    public function __call(string $method, array $arguments): Route
    {
        [$path, $action, $name] = $arguments + [2 => null];
        $route = new Route(strtoupper($method), $this->prefix . $path, $action, $name ?? strtolower(basename(strtr($action[0], '\\', '/')) . '.' . $action[1]));
        $route->steps = $this->steps;
        $this->byMethod[$route->method][] = $route;
        return $this->byName[$route->name] = $route;
    }

    public function under(string $prefix, array $steps, Closure $routes): void
    {
        [$before, $stepsBefore] = [$this->prefix, $this->steps];
        $this->prefix .= $prefix;
        $this->steps = [...$this->steps, ...$steps];
        $routes($this);
        [$this->prefix, $this->steps] = [$before, $stepsBefore];
    }

    /** @return array{Route, array<string, string>} */
    public function find(string $method, string $path): array
    {
        foreach ($this->byMethod[$method] ?? [] as $route) {
            if (str_starts_with($path, rtrim($route->start(), '/')) && ($values = $route->match($path)) !== null) {
                return [$route, $values];
            }
        }
        $others = array_filter(array_keys($this->byMethod), fn(string $other): bool => $other !== $method && array_any($this->byMethod[$other], static fn(Route $route): bool => $route->match($path) !== null));
        throw new Refused($others === [] ? 404 : 405, $others === [] ? "Nothing at $path" : "$path takes " . implode(', ', $others));
    }

    public function address(string $name, mixed ...$values): string
    {
        return ($this->byName[$name] ?? throw new \OutOfBoundsException("No route is called $name"))->address($values);
    }
}
