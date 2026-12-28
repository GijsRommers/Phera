<?php
declare(strict_types=1);

namespace Training\Validation;

use Closure;
use Training\Support\Words;

/**
 * `new Form(['name' => 'needed, text, max 40', 'lines[].amount' => 'needed, whole'])`
 */
final class Form
{
    use Rules;

    /** @var array<string, list<array{string|Closure, list<string>}>> */
    private array $rules = [];
    private array $input = [];

    /** @param array<string, string|list<string|Closure>> $rules */
    public function __construct(array $rules, private readonly array $names = [])
    {
        foreach ($rules as $field => $tests) {
            foreach (is_string($tests) ? preg_split('/\s*,\s*(?![^(]*\))/', $tests) : $tests as $test) {
                if (is_string($test)) {
                    preg_match('/^(\w+)(?:\s+(.+))?$/s', $test, $part);
                    $arguments = isset($part[2]) ? array_map(static fn(string $argument): string => trim($argument, '()'), $part[1] === 'like' ? [$part[2]] : explode('/', $part[2])) : [];
                    $test = $part[1];
                }
                $this->rules[$field][] = [$test, $arguments ?? []];
                unset($arguments);
            }
        }
    }

    /**
     * The values that have a rule, or all that is wrong with them.
     *
     * @return array<string, mixed>
     */
    public function check(array $input): array
    {
        $this->input = $input;
        $good = $wrong = [];
        foreach ($this->rules as $field => $tests) {
            foreach ($this->places($field, $input) as $place => $value) {
                $needed = in_array(['needed', []], $tests, true);
                if ($value === null || $value === '' || $value === []) {
                    if ($needed) {
                        $wrong[$place][] = $this->message($place, 'is needed', []);
                    }
                    continue;
                }
                foreach ($tests as [$test, $arguments]) {
                    if ($test === 'needed') {
                        continue;
                    }
                    $problem = $test instanceof Closure ? $test($value, $input) : $this->{'test' . Words::pascal($test)}($value, ...$arguments);
                    if ($problem !== null) {
                        $wrong[$place][] = $this->message($place, $problem, $arguments);
                        break;
                    }
                }
                if (!isset($wrong[$place])) {
                    $this->put($good, $place, is_string($value) ? trim($value) : $value);
                }
            }
        }
        return $wrong === [] ? $good : throw new Wrong($wrong);
    }

    /** `lines[].amount` is `lines[0].amount` and so on. */
    private function places(string $field, mixed $input, string $before = ''): iterable
    {
        if (!str_contains($field, '[]')) {
            $value = $input;
            foreach (explode('.', trim($field, '.')) as $name) {
                $value = $name === '' ? $value : (is_array($value) ? $value[$name] ?? null : null);
            }
            yield $before . $field => $value;
            return;
        }
        [$list, $rest] = explode('[]', $field, 2);
        foreach ((array) ($input[$list] ?? []) as $index => $item) {
            yield from $this->places($rest, $item, "$before{$list}[$index]");
        }
    }

    private function put(array &$good, string $place, mixed $value): void
    {
        $target = &$good;
        foreach (preg_split('/[.\[\]]+/', $place, -1, PREG_SPLIT_NO_EMPTY) as $name) {
            $target = &$target[$name];
        }
        $target = $value;
    }

    private function message(string $place, string $problem, array $arguments): string
    {
        $last = substr((string) strrchr(".$place", '.'), 1);
        return ucfirst($this->names[$last] ?? str_replace('_', ' ', $last)) . ' ' . Words::fill($problem, $arguments) . '.';
    }
}
