<?php
final class Uses implements Before
{
    private array $seen = [];
    public function note(string $key, mixed $value): void
    {
        $this->seen[$key] = $value;
    }
    public function all(int $turns): array
    {
        for ($i = 0; $i < $turns; $i++) {
            $this->note(Names::LONG, $i * Names::LIMIT);
            $this->note(Names::SHORT, Names::KEYS[$i & 1 ? 'a' : 'b']);
            $this->note(self::SECOND, Names::FACTOR);
        }
        return $this->seen;
    }
    public function name(string $text): string
    {
        return match ($text) {
            Names::LONG => 'long',
            Names::SHORT => 'short',
            Before::FIRST => 'first',
            default => 'none',
        };
    }
}
