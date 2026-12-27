<?php
declare(strict_types=1);

namespace Training\Log;

use Closure;
use JsonSerializable;
use Stringable;
use Throwable;
use Training\Support\Moment;

/**
 * Lines about what happened.
 *
 * @method void debug(string $line, array $with = [])
 * @method void info(string $line, array $with = [])
 * @method void warning(string $line, array $with = [])
 * @method void error(string $line, array $with = [])
 */
final class Journal
{
    private const array LEVELS = ['debug' => 100, 'info' => 200, 'warning' => 300, 'error' => 400];

    /** @var resource */
    private $stream;
    /** @var list<Closure> */
    private array $additions = [];

    public function __construct(private readonly string $channel, private readonly string $least = 'info')
    {
        $this->stream = fopen('php://memory', 'w+b');
    }

    public function always(Closure $addition): static
    {
        array_unshift($this->additions, $addition);
        return $this;
    }

    public function __call(string $level, array $arguments): void
    {
        $weight = self::LEVELS[$level] ?? throw new \BadMethodCallException("No such level: $level");
        if ($weight < self::LEVELS[$this->least]) {
            return;
        }
        [$line, $with] = $arguments + [1 => []];
        $entry = ['at' => Moment::at('2026-12-24 08:00:00'), 'level' => $level, 'line' => $line, 'with' => $with];
        foreach ($this->additions as $addition) {
            $entry = $addition($entry);
        }
        $replace = [];
        foreach ($entry['with'] as $name => $value) {
            if (is_scalar($value) || $value instanceof Stringable) {
                $replace['{' . $name . '}'] = (string) $value;
            }
        }
        fwrite($this->stream, sprintf("[%s] %s.%-7s %s %s\n", $entry['at']->format('Y-m-d\TH:i:s.uP'), $this->channel, strtoupper($level), strtr($entry['line'], $replace), json_encode($this->plain($entry['with']), JSON_UNESCAPED_SLASHES | JSON_PARTIAL_OUTPUT_ON_ERROR)));
    }

    private function plain(mixed $value, int $depth = 0): mixed
    {
        return match (true) {
            $depth > 4 => '…',
            is_array($value) => array_map(fn(mixed $item): mixed => $this->plain($item, $depth + 1), array_slice($value, 0, 50, true)),
            $value instanceof Throwable => ['class' => $value::class, 'line' => $value->getMessage(), 'at' => basename($value->getFile()) . ':' . $value->getLine(), 'trace' => count($value->getTrace())],
            $value instanceof JsonSerializable => $value->jsonSerialize(),
            is_object($value) => [$value::class => get_object_vars($value)],
            is_float($value) && !is_finite($value) => (string) $value,
            default => $value,
        };
    }

    /** @return list<string> */
    public function lines(): array
    {
        rewind($this->stream);
        $lines = [];
        while (($line = fgets($this->stream)) !== false) {
            $lines[] = rtrim($line);
        }
        return $lines;
    }
}
