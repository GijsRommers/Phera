<?php
declare(strict_types=1);

namespace Training\Cache;

use Closure;
use DateInterval;
use DateTimeImmutable;

/** Things that take long to work out, in memory and in files. */
final class Cache
{
    /** @var array<string, array{int, mixed}> */
    private array $memory = [];
    private int $hits = 0;
    private int $misses = 0;

    public function __construct(private readonly string $directory) {}

    private function file(string $name): string
    {
        return $this->directory . '/cache-' . md5($name);
    }

    public function read(string $name, ?bool &$found = null): mixed
    {
        $now = time();
        if (isset($this->memory[$name])) {
            [$until, $value] = $this->memory[$name];
            if ($until > $now) {
                $found = true;
                $this->hits++;
                return $value;
            }
            unset($this->memory[$name]);
        }
        $file = @fopen($this->file($name), 'rb');
        if ($file !== false) {
            flock($file, LOCK_SH);
            $until = (int) fgets($file);
            $content = $until > $now ? stream_get_contents($file) : null;
            fclose($file);
            if ($content !== null) {
                $this->memory[$name] = [$until, unserialize($content)];
                $found = true;
                $this->hits++;
                return $this->memory[$name][1];
            }
        }
        $found = false;
        $this->misses++;
        return null;
    }

    public function write(string $name, mixed $value, int|DateInterval $for = 60): void
    {
        $until = is_int($for) ? time() + $for : new DateTimeImmutable()->add($for)->getTimestamp();
        $this->memory[$name] = [$until, $value];
        file_put_contents($this->file($name), $until . "\n" . serialize($value), LOCK_EX);
    }

    public function ask(string $name, int|DateInterval $for, Closure $answer): mixed
    {
        $value = $this->read($name, $found);
        if (!$found) {
            $this->write($name, $value = $answer(), $for);
        }
        return $value;
    }

    public function drop(string $name): bool
    {
        unset($this->memory[$name]);
        $file = $this->file($name);
        return is_file($file) && unlink($file);
    }

    /** @return array{hits: int, misses: int} */
    public function report(): array
    {
        return ['hits' => $this->hits, 'misses' => $this->misses];
    }
}
