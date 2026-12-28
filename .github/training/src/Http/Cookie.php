<?php
declare(strict_types=1);

namespace Training\Http;

use Stringable;

final readonly class Cookie implements Stringable
{
    public function __construct(
        public string $name,
        public string $value,
        public int $lifetime = 0,
        public string $path = '/',
        public bool $secret = true,
        public string $sameSite = 'Lax',
    ) {
        if ($name === '' || strpbrk($name, "=,; \t\r\n") !== false) {
            throw new \InvalidArgumentException(sprintf('"%s" is no name for a cookie', $name));
        }
    }

    public function __toString(): string
    {
        $parts = [$this->name . '=' . rawurlencode($this->value)];
        if ($this->lifetime !== 0) {
            $parts[] = 'Expires=' . gmdate('D, d M Y H:i:s T', time() + $this->lifetime);
            $parts[] = 'Max-Age=' . max(0, $this->lifetime);
        }
        $parts[] = "Path={$this->path}";
        if ($this->secret) {
            $parts[] = 'HttpOnly';
        }
        $parts[] = "SameSite={$this->sameSite}";
        return implode('; ', $parts);
    }
}
