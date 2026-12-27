<?php
declare(strict_types=1);

namespace Training;

/** Static calls, late static binding, traits and magic methods, as in most frameworks. */
abstract class Facade
{
    /** @var array<string, object> */
    protected static array $resolved = [];

    abstract protected static function accessor(): string;

    public static function root(): object
    {
        $name = static::accessor();
        return static::$resolved[$name] ??= new $name();
    }

    public static function __callStatic(string $method, array $arguments): mixed
    {
        return static::root()->$method(...$arguments);
    }
}

trait Tappable
{
    private static int $taps = 0;

    public function tap(callable $callback): static
    {
        self::$taps++;
        $callback($this);
        return $this;
    }

    public static function taps(): int
    {
        return self::$taps;
    }
}

trait Macroable
{
    /** @var array<string, \Closure> */
    protected static array $macros = [];

    public static function macro(string $name, \Closure $macro): void
    {
        static::$macros[$name] = $macro;
    }

    public function __call(string $method, array $arguments): mixed
    {
        $macro = static::$macros[$method] ?? throw new \BadMethodCallException(sprintf('%s::%s()', static::class, $method));
        return $macro->bindTo($this, static::class)(...$arguments);
    }
}

enum Status: string
{
    case Draft = 'draft';
    case Published = 'published';

    public function label(): string
    {
        return ucfirst($this->value);
    }
}

class Text implements \Stringable
{
    use Macroable, Tappable;

    /** @var array<string, string> */
    private static array $snake = [];

    final public function __construct(protected string $value = '') {}

    public static function of(string $value): static
    {
        return new static($value);
    }

    public static function snake(string $value, string $delimiter = '_'): string
    {
        return self::$snake[$value . $delimiter] ??= ctype_lower($value) ? $value
            : mb_strtolower(preg_replace('/(.)(?=[A-Z])/u', '$1' . $delimiter, preg_replace('/\s+/u', '', ucwords($value))), 'UTF-8');
    }

    public function limit(int $length, string $end = '…'): static
    {
        return mb_strwidth($this->value, 'UTF-8') <= $length ? $this : new static(rtrim(mb_strimwidth($this->value, 0, $length, '', 'UTF-8')) . $end);
    }

    public function contains(string ...$needles): bool
    {
        foreach ($needles as $needle) {
            if ($needle !== '' && mb_strpos($this->value, $needle) !== false) {
                return true;
            }
        }
        return false;
    }

    public function when(bool $condition, callable $then): static
    {
        return $condition ? ($then($this) ?? $this) : $this;
    }

    public function append(string ...$parts): static
    {
        return new static($this->value . implode('', $parts));
    }

    public function __toString(): string
    {
        return $this->value;
    }
}

class Registry
{
    /** @var array<string, mixed> */
    private array $items = ['app' => ['name' => 'Training', 'debug' => false, 'locales' => ['en', 'nl']]];

    public function get(string $key, mixed $default = null): mixed
    {
        $value = $this->items;
        foreach (explode('.', $key) as $part) {
            if (!is_array($value) || !array_key_exists($part, $value)) {
                return $default instanceof \Closure ? $default() : $default;
            }
            $value = $value[$part];
        }
        return $value;
    }

    public function set(string $key, mixed $value): void
    {
        $target = &$this->items;
        foreach (explode('.', $key) as $part) {
            $target[$part] ??= [];
            $target = &$target[$part];
        }
        $target = $value;
    }

    public function merge(array ...$more): array
    {
        return $this->items = array_replace_recursive($this->items, ...$more);
    }
}

final class Config extends Facade
{
    protected static function accessor(): string
    {
        return Registry::class;
    }
}

final class Catalog
{
    /** @return array<string, mixed> */
    public static function build(\DateTimeInterface $now): array
    {
        Text::macro('shout', function (string $end = '!'): string {
            return strtoupper((string) $this) . $end;
        });
        Config::set('mail.from.address', 'shop@example.org');
        Config::merge(['app' => ['debug' => true]], ['cache' => ['ttl' => 60]]);
        $rows = [];
        foreach (range(1, 15) as $number) {
            $name = Text::of("ProductName{$number}Größe")
                ->tap(static fn(Text $text): bool => $text->contains('9', 'ß'))
                ->when($number % 2 === 0, static fn(Text $text): Text => $text->append(' ', str_pad((string) $number, 4, '0', STR_PAD_LEFT)))
                ->limit(18);
            $status = Status::tryFrom($number % 3 === 0 ? 'draft' : 'published') ?? Status::Draft;
            $date = clone $now;
            $rows[Text::snake((string) $name)] = [
                'name' => $name->shout(),
                'status' => $status->label(),
                'available' => $date->modify("+$number days")->format('Y-m-d'),
                'prices' => array_map(static fn(int $quantity): string => number_format($quantity * 1.21, 2, ',', '.'), [1, $number, $number * 100]),
            ];
        }
        uksort($rows, strnatcmp(...));
        ['app' => ['name' => $app], 'mail' => ['from' => $from]] = ['app' => Config::get('app'), 'mail' => Config::get('mail')];
        return compact('app', 'from', 'rows') + [
            'missing' => Config::get('app.none.deep', static fn(): string => 'default'),
            'taps' => Text::taps(),
            'traits' => class_uses(Text::class),
            'groups' => array_count_values(array_column($rows, 'status')),
            'serialized' => strlen(serialize($rows)) === strlen(serialize(unserialize(serialize($rows)))),
        ];
    }
}
