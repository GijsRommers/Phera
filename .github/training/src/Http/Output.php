<?php
declare(strict_types=1);

namespace Training\Http;

use JsonSerializable;

/** What goes back. Every change makes a copy. */
class Output
{
    /** @var array<string, list<string>> */
    private array $headers = [];
    /** @var array<string, Cookie> */
    private array $cookies = [];

    public function __construct(private string $body = '', private int $status = 200, array $headers = [])
    {
        foreach ($headers as $name => $value) {
            $this->headers[strtolower($name)] = array_map(strval(...), (array) $value);
        }
    }

    public static function html(string $body, int $status = 200): static
    {
        return new static($body, $status, ['Content-Type' => 'text/html; charset=utf-8']);
    }

    public static function json(array|JsonSerializable $data, int $status = 200): static
    {
        $flags = JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_HEX_TAG | JSON_HEX_AMP | JSON_PRESERVE_ZERO_FRACTION;
        return new static(json_encode($data, $flags), $status, ['Content-Type' => 'application/json']);
    }

    public static function to(string $address, int $status = 302): static
    {
        return new static('', $status, ['Location' => $address]);
    }

    public function header(string $name, string ...$values): static
    {
        $copy = clone $this;
        $copy->headers[strtolower($name)] = $values;
        return $copy;
    }

    public function cookie(Cookie $cookie): static
    {
        $copy = clone $this;
        $copy->cookies[$cookie->name] = $cookie;
        return $copy;
    }

    public function status(): int
    {
        return $this->status;
    }

    public function body(): string
    {
        return $this->body;
    }

    /** Leaves the body out when the client has it already. */
    public function unlessKnown(Input $input): static
    {
        if ($this->status !== 200 || $input->method !== 'GET') {
            return $this;
        }
        $tag = '"' . substr(hash('sha256', $this->body), 0, 24) . '"';
        $known = preg_split('/\s*,\s*/', $input->headers['if-none-match'] ?? '', -1, PREG_SPLIT_NO_EMPTY);
        $copy = $this->header('ETag', $tag);
        if (in_array($tag, $known, true)) {
            $copy->status = 304;
            $copy->body = '';
        }
        return $copy;
    }

    public function send(): void
    {
        if (!headers_sent()) {
            http_response_code($this->status);
            foreach ($this->headers as $name => $values) {
                $name = ucwords($name, '-');
                foreach ($values as $index => $value) {
                    header("$name: $value", $index === 0);
                }
            }
            foreach ($this->cookies as $cookie) {
                header("Set-Cookie: $cookie", false);
            }
        }
        echo $this->body;
    }
}
