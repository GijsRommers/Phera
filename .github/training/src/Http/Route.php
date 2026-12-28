<?php
declare(strict_types=1);

namespace Training\Http;

/** `/orders/{id:\d+}/{tab=lines}`: a path with names in it. */
final class Route
{
    private string $pattern;
    /** @var array<string, ?string> */
    private array $names = [];
    /** @var list<class-string<Step>> */
    public array $steps = [];

    public function __construct(
        public readonly string $method,
        public readonly string $path,
        public readonly array $action,
        public readonly string $name,
    ) {
        $this->pattern = '{^' . preg_replace_callback(
            '~(/?)\{(\w+)(?::([^}=]+))?(=[^}]*)?\}~',
            function (array $part): string {
                [, $slash, $name, $form] = $part + ['', '', '', ''];
                $given = isset($part[4]);
                $this->names[$name] = $given ? substr($part[4], 1) : null;
                $form = $form === '' ? '[^/]+' : $form;
                return $given ? "(?:$slash(?<$name>$form))?" : "$slash(?<$name>$form)";
            },
            $path,
        ) . '$}uD';
    }

    /** @return array<string, string>|null */
    public function match(string $path): ?array
    {
        if (preg_match($this->pattern, $path, $found, PREG_UNMATCHED_AS_NULL) !== 1) {
            return null;
        }
        $values = [];
        foreach ($this->names as $name => $otherwise) {
            $values[$name] = $found[$name] ?? $otherwise;
        }
        return $values;
    }

    public function start(): string
    {
        return strstr($this->path . '{', '{', true);
    }

    public function address(array $values = []): string
    {
        $path = preg_replace_callback('~(/?)\{(\w+)[^}]*\}~', function (array $part) use (&$values): string {
            $value = $values[$part[2]] ?? $this->names[$part[2]] ?? null;
            unset($values[$part[2]]);
            if ($value === null) {
                throw new \InvalidArgumentException("{$this->name} needs a value for {$part[2]}");
            }
            return $value === $this->names[$part[2]] ? '' : $part[1] . rawurlencode((string) $value);
        }, $this->path);
        return $path . ($values === [] ? '' : '?' . http_build_query($values, '', '&', PHP_QUERY_RFC3986));
    }
}
