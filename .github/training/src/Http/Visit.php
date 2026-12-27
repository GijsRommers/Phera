<?php
declare(strict_types=1);

namespace Training\Http;

use Training\Support\Words;

/** What is kept about a visitor between requests, in a file for each. */
final class Visit
{
    private array $values = [];
    private array $brief = [];
    private bool $changed = false;

    private function __construct(private string $id, private readonly string $directory) {}

    public static function resume(?string $id, string $directory): self
    {
        $visit = new self($id !== null && preg_match('/^[\w-]{16,40}$/', $id) ? $id : Words::token(), $directory);
        $file = $visit->file();
        if (is_file($file) && filemtime($file) > time() - 7200) {
            $kept = @unserialize((string) file_get_contents($file), ['allowed_classes' => false]);
            [$visit->values, $visit->brief] = is_array($kept) ? $kept + [[], []] : [[], []];
        }
        return $visit;
    }

    private function file(): string
    {
        return $this->directory . DIRECTORY_SEPARATOR . 'visit-' . $this->id;
    }

    public function id(): string
    {
        return $this->id;
    }

    public function get(string $name, mixed $otherwise = null): mixed
    {
        return $this->values[$name] ?? $this->brief[$name] ?? $otherwise;
    }

    public function put(string $name, mixed $value): void
    {
        if (($this->values[$name] ?? null) !== $value) {
            $this->values[$name] = $value;
            $this->changed = true;
        }
    }

    /** For the next request only. */
    public function tell(string $name, mixed $value): void
    {
        $this->values['next'][$name] = $value;
        $this->changed = true;
    }

    public function mark(): string
    {
        if (!isset($this->values['mark'])) {
            $this->put('mark', Words::token(24));
        }
        return $this->values['mark'];
    }

    public function keep(): void
    {
        $next = $this->values['next'] ?? [];
        if (!$this->changed && $this->brief === $next) {
            return;
        }
        unset($this->values['next']);
        $temporary = tempnam($this->directory, 'visit');
        file_put_contents($temporary, serialize([$this->values, $next]), LOCK_EX);
        rename($temporary, $this->file());
    }
}
