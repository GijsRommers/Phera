<?php
declare(strict_types=1);

// Generic PHP training script covering guarded-loop execution (alive __destruct),
// magic accessors, WeakMap, cloning, regex, dates, JSON, mbstring, formatting,
// closures, array callbacks, traits, class constants, and exceptions.

final class ScopeGuard {
    public int $closed = 0;
    public function __destruct() { $this->closed++; }
}

trait HasLabel {
    public function label(): string { return static::class . ':' . $this->id; }
}

class Record {
    use HasLabel;
    public const KIND = 'record';
    public int $id;
    public string $name;
    public array $attributes = [];
    public array $casts = ['score' => 'float', 'active' => 'bool'];
    public ?Record $parent = null;

    public function __construct(int $id, string $name, array $attributes) {
        $this->id = $id;
        $this->name = $name;
        $this->attributes = $attributes;
    }

    public function __get(string $key): mixed {
        return $this->attributes[$key] ?? null;
    }

    public function __isset(string $key): bool {
        return isset($this->attributes[$key]);
    }

    public function __clone(): void {
        $this->attributes['cloned'] = true;
    }

    public function summary(): array {
        $slug = preg_replace_callback('/[A-Z]/', static fn(array $m): string => '-' . strtolower($m[0]), $this->name);
        $tag = '';
        if (preg_match('/^([a-z0-9_-]+)/i', $slug, $match)) {
            $tag = $match[1];
        }
        $dt = new DateTimeImmutable('2026-06-15 12:30:45', new DateTimeZone('UTC'));
        $formatted = $dt->format('Y-m-d\TH:i:sP');
        $excerpt = mb_substr($this->title ?? $this->name, 0, 12, 'UTF-8');
        return [
            'kind' => self::KIND,
            'label' => $this->label(),
            'tag' => $tag,
            'excerpt' => $excerpt,
            'len' => mb_strlen($excerpt, 'UTF-8'),
            'score' => sprintf('%.2f', (float) ($this->score ?? 0)),
            'at' => $formatted,
            'parent' => $this->parent?->name,
        ];
    }
}

$guard = new ScopeGuard();
$cache = new WeakMap();
$root = new Record(0, 'RootNode', ['title' => 'Héllo Wörld — Phera', 'score' => 98.5]);
$records = [];
for ($i = 1; $i <= 40; $i++) {
    $r = new Record($i, 'ItemName' . $i, ['title' => 'Entry #' . $i . ' café', 'score' => $i * 1.25, 'active' => ($i % 2) === 0]);
    $r->parent = $root;
    $records[] = $r;
    $cache[$r] = $i * 3;
}

$total = 0;
for ($round = 0, $rounds = PHP_SAPI === 'cli' ? 250 : 3; $round < $rounds; $round++) {
    $rows = array_map(static function (Record $r) use ($cache): array {
        $copy = clone $r;
        $s = $copy->summary();
        $s['cached'] = $cache[$r] ?? 0;
        return $s;
    }, $records);
    $filtered = array_filter($rows, static fn(array $row): bool => $row['cached'] > 0);
    $json = json_encode(array_values($filtered));
    $decoded = json_decode($json, true);
    $total += count($decoded) + strlen(implode(',', array_column($decoded, 'tag')));
    if (($round % 50) === 0) {
        try {
            throw new RuntimeException('expected');
        } catch (RuntimeException $e) {
            $total += strlen($e->getMessage());
        } finally {
            $total += 1;
        }
    }
}
echo $total, "\n";
